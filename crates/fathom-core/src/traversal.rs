use std::{
    collections::HashSet,
    fs, io,
    path::{Path, PathBuf},
    sync::Arc,
    time::SystemTime,
};

use crate::{
    cancellation::CancellationToken,
    errors::{ScanError, ScanErrorKind, ScanFailure, map_io_error},
    events::{ScanEvent, ScanEventSink},
    model::{
        Node, NodeId, NodeKind, NodeScanState, ScanId, ScanOptions, ScanResult, ScanStats,
        ScanStatus,
    },
    platform,
};

/// Number of filesystem entries processed between throttled `ScanProgress`
/// emissions. The scanner discovers individual nodes far faster than any UI can
/// consume them, so progress is summarised rather than emitted per entry.
const PROGRESS_EMIT_INTERVAL: u64 = 256;

pub(crate) struct TraversalContext {
    scan_id: ScanId,
    options: ScanOptions,
    cancellation: CancellationToken,
    sink: Arc<dyn ScanEventSink>,
    nodes: Vec<Node>,
    errors: Vec<ScanError>,
    stats: ScanStats,
    root_id: NodeId,
    root_device: Option<u64>,
    root_metadata: Option<fs::Metadata>,
    entries_since_progress: u64,
    visited_directories: HashSet<PathBuf>,
}

impl TraversalContext {
    pub(crate) fn new(
        scan_id: ScanId,
        options: ScanOptions,
        cancellation: CancellationToken,
        sink: Arc<dyn ScanEventSink>,
    ) -> Result<Self, ScanFailure> {
        let metadata = fs::symlink_metadata(&options.root_path).map_err(|error| ScanFailure {
            scan_id: scan_id.clone(),
            error: map_io_error(options.root_path.clone(), &error),
        })?;

        let root_name = options
            .root_path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| options.root_path.display().to_string());
        let root_id = NodeId(0);
        let root_physical = physical_for(options.calculate_physical_size, &metadata);
        let root = Self::node_from_metadata(
            root_id,
            None,
            options.root_path.clone(),
            root_name,
            &metadata,
            root_physical,
        );

        let mut visited_directories = HashSet::new();
        if metadata.is_dir() {
            if let Ok(canonical) = options.root_path.canonicalize() {
                visited_directories.insert(canonical);
            }
        }

        let root_device = device_id(&metadata);

        Ok(Self {
            scan_id,
            options,
            cancellation,
            sink,
            nodes: vec![root],
            errors: Vec::new(),
            stats: ScanStats::default(),
            root_id,
            root_device,
            root_metadata: Some(metadata),
            entries_since_progress: 0,
            visited_directories,
        })
    }

    pub(crate) fn run(&mut self) -> Result<ScanResult, ScanFailure> {
        let root_metadata = self.root_metadata.take().ok_or_else(|| ScanFailure {
            scan_id: self.scan_id.clone(),
            error: ScanError::new(
                self.node(self.root_id).path.clone(),
                ScanErrorKind::MetadataUnavailable,
                "root metadata unavailable",
            ),
        })?;
        let root_path = self.node(self.root_id).path.clone();

        self.sink.emit(ScanEvent::NodeDiscovered {
            scan_id: self.scan_id.clone(),
            node: self.node(self.root_id).clone(),
        });

        self.scan_node(self.root_id, 0, &root_metadata, &root_path);
        self.stats.apparent_bytes = self.node(self.root_id).apparent_bytes;
        self.emit_progress_now(None);

        // Move the accumulated tree out rather than cloning it; a large scan can
        // hold millions of nodes and the context is discarded after this call.
        Ok(ScanResult {
            scan_id: std::mem::take(&mut self.scan_id),
            root_id: self.root_id,
            nodes: std::mem::take(&mut self.nodes),
            stats: std::mem::take(&mut self.stats),
            errors: std::mem::take(&mut self.errors),
            status: ScanStatus::Running,
        })
    }

    pub(crate) fn is_cancelled(&self) -> bool {
        self.cancellation.is_cancelled()
    }

    /// Dispatches a single already-stat'd node to the right handler.
    ///
    /// The metadata is supplied by the caller (obtained once while listing the
    /// parent directory), so no entry is stat'd twice and a vanished entry can
    /// never abort the scan.
    fn scan_node(
        &mut self,
        node_id: NodeId,
        depth: usize,
        symlink_metadata: &fs::Metadata,
        path: &Path,
    ) {
        if self.cancellation.is_cancelled() {
            self.node_mut(node_id).scan_state = NodeScanState::Partial;
            return;
        }

        let file_type = symlink_metadata.file_type();

        if file_type.is_dir() {
            self.scan_directory(node_id, depth, path);
        } else if file_type.is_symlink() {
            if self.options.follow_symlinks {
                match fs::metadata(path) {
                    Ok(target) if target.is_dir() => self.scan_directory(node_id, depth, path),
                    Ok(target) => self.finish_file_like_node(node_id, target.len()),
                    Err(error) => {
                        self.record_error(Some(node_id), path.to_path_buf(), &error);
                        self.finish_special_node(node_id);
                    }
                }
            } else {
                self.finish_special_node(node_id);
            }
        } else if file_type.is_file() {
            self.finish_file_like_node(node_id, symlink_metadata.len());
        } else {
            self.finish_special_node(node_id);
        }
    }

    fn scan_directory(&mut self, node_id: NodeId, depth: usize, path: &Path) {
        self.stats.directories_scanned += 1;
        self.node_mut(node_id).scan_state = NodeScanState::Scanning;

        if let Some(max_depth) = self.options.max_depth
            && depth >= max_depth
        {
            self.complete_directory(node_id, false);
            return;
        }

        let read_dir = match fs::read_dir(path) {
            Ok(entries) => entries,
            Err(error) => {
                self.record_error(Some(node_id), path.to_path_buf(), &error);
                self.node_mut(node_id).scan_state = NodeScanState::Error;
                self.emit_directory_completed(node_id);
                return;
            }
        };

        // Descend into child directories only after this directory's handle is
        // released, so the number of open directory handles stays O(1) instead
        // of O(tree depth). Leaf entries are finished inline as they are read.
        let mut subdirectories: Vec<(NodeId, fs::Metadata)> = Vec::new();
        let mut cancelled = false;

        for entry in read_dir {
            if self.cancellation.is_cancelled() {
                cancelled = true;
                break;
            }

            let entry = match entry {
                Ok(entry) => entry,
                Err(error) => {
                    self.record_error(Some(node_id), path.to_path_buf(), &error);
                    continue;
                }
            };

            let child_path = entry.path();
            let child_name = entry.file_name().to_string_lossy().into_owned();
            if !self.options.include_hidden && platform::is_hidden(&child_name) {
                continue;
            }

            let child_metadata = match fs::symlink_metadata(&child_path) {
                Ok(metadata) => metadata,
                Err(error) => {
                    // The entry disappeared or became unreadable between listing
                    // and stat (a normal race). Record it and keep scanning.
                    self.record_error(Some(node_id), child_path, &error);
                    continue;
                }
            };

            let child_file_type = child_metadata.file_type();

            if self.options.follow_symlinks
                && child_file_type.is_symlink()
                && matches!(fs::metadata(&child_path), Ok(metadata) if metadata.is_dir())
            {
                match child_path.canonicalize() {
                    Ok(canonical) if self.visited_directories.contains(&canonical) => {
                        self.record_custom_error(
                            Some(node_id),
                            child_path,
                            ScanErrorKind::LoopDetected,
                            "symlink loop detected",
                        );
                        continue;
                    }
                    Ok(canonical) => {
                        self.visited_directories.insert(canonical);
                    }
                    Err(error) => {
                        self.record_error(Some(node_id), child_path, &error);
                        continue;
                    }
                }
            }

            let child_id = self.push_node(node_id, child_path, child_name, &child_metadata);

            let mut descend_later = false;
            if child_file_type.is_dir() {
                if crosses_filesystem(
                    self.options.stay_on_same_filesystem,
                    self.root_device,
                    device_id(&child_metadata),
                ) {
                    // Different filesystem; record the boundary without descending.
                    let node = self.node_mut(child_id);
                    node.kind = NodeKind::MountPoint;
                    node.scan_state = NodeScanState::Complete;
                } else {
                    subdirectories.push((child_id, child_metadata));
                    descend_later = true;
                }
            } else if child_file_type.is_symlink() && self.options.follow_symlinks {
                let child_path = self.node(child_id).path.clone();
                match fs::metadata(&child_path) {
                    Ok(target) if target.is_dir() => {
                        self.scan_directory(child_id, depth + 1, &child_path)
                    }
                    Ok(target) => self.finish_file_like_node(child_id, target.len()),
                    Err(error) => {
                        self.record_error(Some(child_id), child_path, &error);
                        self.finish_special_node(child_id);
                    }
                }
            } else if child_file_type.is_file() {
                self.finish_file_like_node(child_id, child_metadata.len());
            } else {
                self.finish_special_node(child_id);
            }

            if !descend_later {
                self.attach_child(node_id, child_id);
            }
            self.maybe_emit_progress(child_id);
        }

        for (child_id, child_metadata) in subdirectories {
            if self.cancellation.is_cancelled() {
                cancelled = true;
                break;
            }
            let child_path = self.node(child_id).path.clone();
            self.scan_node(child_id, depth + 1, &child_metadata, &child_path);
            self.attach_child(node_id, child_id);
        }

        self.complete_directory(node_id, cancelled);
    }

    fn finish_file_like_node(&mut self, node_id: NodeId, bytes: u64) {
        let node = self.node_mut(node_id);
        node.apparent_bytes = bytes;
        node.file_count = 1;
        node.scan_state = NodeScanState::Complete;
        self.stats.files_scanned += 1;
        self.stats.apparent_bytes += bytes;
    }

    fn finish_special_node(&mut self, node_id: NodeId) {
        self.node_mut(node_id).scan_state = NodeScanState::Complete;
    }

    fn complete_directory(&mut self, node_id: NodeId, cancelled: bool) {
        let has_errors = !self.node(node_id).errors.is_empty();
        self.node_mut(node_id).scan_state = if cancelled || has_errors {
            NodeScanState::Partial
        } else {
            NodeScanState::Complete
        };
        self.emit_directory_completed(node_id);
    }

    fn attach_child(&mut self, parent_id: NodeId, child_id: NodeId) {
        // Copy the few aggregate fields out without cloning the whole child node.
        let (child_bytes, child_physical, child_files, child_dirs, child_is_dir) = {
            let child = self.node(child_id);
            (
                child.apparent_bytes,
                child.physical_bytes,
                child.file_count,
                child.directory_count,
                child.kind == NodeKind::Directory,
            )
        };
        let parent = self.node_mut(parent_id);
        parent.children.push(child_id);
        parent.child_count = parent.children.len() as u64;
        parent.apparent_bytes += child_bytes;
        parent.physical_bytes = sum_physical(parent.physical_bytes, child_physical);
        parent.file_count += child_files;
        parent.directory_count += if child_is_dir {
            1 + child_dirs
        } else {
            child_dirs
        };
    }

    fn push_node(
        &mut self,
        parent_id: NodeId,
        path: PathBuf,
        name: String,
        metadata: &fs::Metadata,
    ) -> NodeId {
        let node_id = NodeId(self.nodes.len() as u32);
        let physical_bytes = physical_for(self.options.calculate_physical_size, metadata);
        let node = Self::node_from_metadata(
            node_id,
            Some(parent_id),
            path,
            name,
            metadata,
            physical_bytes,
        );
        self.nodes.push(node.clone());
        self.sink.emit(ScanEvent::NodeDiscovered {
            scan_id: self.scan_id.clone(),
            node,
        });
        node_id
    }

    fn emit_directory_completed(&self, node_id: NodeId) {
        let node = self.node(node_id);
        self.sink.emit(ScanEvent::DirectoryCompleted {
            scan_id: self.scan_id.clone(),
            node_id,
            apparent_bytes: node.apparent_bytes,
            file_count: node.file_count,
            directory_count: node.directory_count,
        });
    }

    /// Emits a progress summary at most once per [`PROGRESS_EMIT_INTERVAL`]
    /// processed entries to keep channel and UI load bounded on large scans.
    fn maybe_emit_progress(&mut self, current_node: NodeId) {
        self.entries_since_progress += 1;
        if self.entries_since_progress >= PROGRESS_EMIT_INTERVAL {
            self.entries_since_progress = 0;
            let current_path = self.node(current_node).path.clone();
            self.emit_progress_now(Some(current_path));
        }
    }

    fn emit_progress_now(&self, current_path: Option<PathBuf>) {
        self.sink.emit(ScanEvent::ScanProgress {
            scan_id: self.scan_id.clone(),
            files_scanned: self.stats.files_scanned,
            directories_scanned: self.stats.directories_scanned,
            apparent_bytes: self.node(self.root_id).apparent_bytes,
            errors: self.stats.error_count,
            current_path,
        });
    }

    fn record_error(&mut self, node_id: Option<NodeId>, path: PathBuf, error: &io::Error) {
        let scan_error = map_io_error(path, error);
        self.record_scan_error(node_id, scan_error);
    }

    fn record_custom_error(
        &mut self,
        node_id: Option<NodeId>,
        path: PathBuf,
        kind: ScanErrorKind,
        message: impl Into<String>,
    ) {
        self.record_scan_error(node_id, ScanError::new(path, kind, message));
    }

    fn record_scan_error(&mut self, node_id: Option<NodeId>, scan_error: ScanError) {
        if let Some(node_id) = node_id {
            let node = self.node_mut(node_id);
            node.errors.push(scan_error.clone());
        }
        self.stats.error_count += 1;
        self.errors.push(scan_error.clone());
        self.sink.emit(ScanEvent::ScanError {
            scan_id: self.scan_id.clone(),
            error: scan_error,
        });
    }

    fn node(&self, node_id: NodeId) -> &Node {
        &self.nodes[node_id.0 as usize]
    }

    fn node_mut(&mut self, node_id: NodeId) -> &mut Node {
        &mut self.nodes[node_id.0 as usize]
    }

    fn node_from_metadata(
        node_id: NodeId,
        parent_id: Option<NodeId>,
        path: PathBuf,
        name: String,
        metadata: &fs::Metadata,
        physical_bytes: Option<u64>,
    ) -> Node {
        let file_type = metadata.file_type();
        let kind = if file_type.is_file() {
            NodeKind::File
        } else if file_type.is_dir() {
            NodeKind::Directory
        } else if file_type.is_symlink() {
            NodeKind::Symlink
        } else {
            NodeKind::Special
        };

        Node {
            id: node_id,
            parent_id,
            name,
            path: path.clone(),
            kind,
            apparent_bytes: if metadata.is_file() {
                metadata.len()
            } else {
                0
            },
            physical_bytes,
            file_count: 0,
            directory_count: 0,
            child_count: 0,
            children: Vec::new(),
            extension: path
                .extension()
                .map(|ext| ext.to_string_lossy().into_owned()),
            modified_at: metadata
                .modified()
                .ok()
                .and_then(system_time_to_unix_seconds),
            scan_state: NodeScanState::Pending,
            errors: Vec::new(),
        }
    }
}

fn system_time_to_unix_seconds(value: SystemTime) -> Option<u64> {
    value
        .duration_since(SystemTime::UNIX_EPOCH)
        .ok()
        .map(|duration| duration.as_secs())
}

/// Physical-size seed for a freshly discovered node.
///
/// Returns `None` when physical sizing is disabled. Regular files get their
/// allocated-on-disk size; directories and other containers start at `Some(0)`
/// so their children can be summed into them.
fn physical_for(calculate_physical_size: bool, metadata: &fs::Metadata) -> Option<u64> {
    if !calculate_physical_size {
        return None;
    }
    if metadata.is_file() {
        platform::physical_size(metadata)
    } else {
        Some(0)
    }
}

/// Folds a child's physical size into a parent's running total, preserving the
/// "unknown" (`None`) state only when neither value is known.
fn sum_physical(parent: Option<u64>, child: Option<u64>) -> Option<u64> {
    match (parent, child) {
        (Some(p), Some(c)) => Some(p + c),
        (Some(p), None) => Some(p),
        (None, Some(c)) => Some(c),
        (None, None) => None,
    }
}

/// Identifies the filesystem a path lives on, where the platform exposes it.
///
/// On Unix this is the device id from `stat`. On platforms where it is not
/// readily available the device is unknown and filesystem boundaries cannot be
/// enforced.
fn device_id(metadata: &fs::Metadata) -> Option<u64> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        Some(metadata.dev())
    }
    #[cfg(not(unix))]
    {
        let _ = metadata;
        None
    }
}

/// Decides whether descending into a child directory would cross a filesystem
/// boundary that the user asked the scanner to respect.
///
/// Returns `false` (i.e. descend) whenever the option is disabled or either
/// device is unknown, so that an inability to detect the boundary never causes
/// data to be silently dropped.
fn crosses_filesystem(
    stay_on_same_filesystem: bool,
    root_device: Option<u64>,
    child_device: Option<u64>,
) -> bool {
    if !stay_on_same_filesystem {
        return false;
    }
    match (root_device, child_device) {
        (Some(root), Some(child)) => root != child,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::crosses_filesystem;

    #[test]
    fn does_not_cross_when_option_disabled() {
        assert!(!crosses_filesystem(false, Some(1), Some(2)));
    }

    #[test]
    fn crosses_when_devices_differ_and_option_enabled() {
        assert!(crosses_filesystem(true, Some(1), Some(2)));
    }

    #[test]
    fn stays_when_devices_match() {
        assert!(!crosses_filesystem(true, Some(7), Some(7)));
    }

    #[test]
    fn does_not_cross_when_device_unknown() {
        assert!(!crosses_filesystem(true, None, Some(2)));
        assert!(!crosses_filesystem(true, Some(1), None));
    }
}
