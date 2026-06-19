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

pub(crate) struct TraversalContext {
    scan_id: ScanId,
    options: ScanOptions,
    cancellation: CancellationToken,
    sink: Arc<dyn ScanEventSink>,
    nodes: Vec<Node>,
    errors: Vec<ScanError>,
    stats: ScanStats,
    root_id: NodeId,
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
        let root = Self::node_from_metadata(
            root_id,
            None,
            options.root_path.clone(),
            root_name,
            &metadata,
            None,
        );

        let mut visited_directories = HashSet::new();
        if metadata.is_dir() {
            if let Ok(canonical) = options.root_path.canonicalize() {
                visited_directories.insert(canonical);
            }
        }

        Ok(Self {
            scan_id,
            options,
            cancellation,
            sink,
            nodes: vec![root],
            errors: Vec::new(),
            stats: ScanStats::default(),
            root_id,
            visited_directories,
        })
    }

    pub(crate) fn run(&mut self) -> Result<ScanResult, ScanFailure> {
        self.sink.emit(ScanEvent::NodeDiscovered {
            scan_id: self.scan_id.clone(),
            node: self.nodes[self.root_id.0 as usize].clone(),
        });
        self.scan_existing_node(self.root_id, 0)?;
        self.stats.apparent_bytes = self.node(self.root_id).apparent_bytes;
        Ok(ScanResult {
            scan_id: self.scan_id.clone(),
            root_id: self.root_id,
            nodes: self.nodes.clone(),
            stats: self.stats.clone(),
            errors: self.errors.clone(),
            status: ScanStatus::Running,
        })
    }

    pub(crate) fn is_cancelled(&self) -> bool {
        self.cancellation.is_cancelled()
    }

    fn scan_existing_node(&mut self, node_id: NodeId, depth: usize) -> Result<(), ScanFailure> {
        if self.cancellation.is_cancelled() {
            self.node_mut(node_id).scan_state = NodeScanState::Partial;
            return Ok(());
        }

        let path = self.node(node_id).path.clone();
        let symlink_metadata = fs::symlink_metadata(&path).map_err(|error| ScanFailure {
            scan_id: self.scan_id.clone(),
            error: map_io_error(path.clone(), &error),
        })?;

        let file_type = symlink_metadata.file_type();
        let resolved_metadata = if file_type.is_symlink() && self.options.follow_symlinks {
            match fs::metadata(&path) {
                Ok(metadata) => Some(metadata),
                Err(error) => {
                    self.record_error(Some(node_id), path.clone(), &error);
                    None
                }
            }
        } else {
            None
        };

        if file_type.is_dir() {
            self.scan_directory(node_id, depth, &path)?;
        } else if file_type.is_symlink() {
            if let Some(target_metadata) = resolved_metadata.as_ref() {
                if target_metadata.is_dir() {
                    self.scan_directory(node_id, depth, &path)?;
                } else {
                    self.finish_file_like_node(node_id, target_metadata.len());
                }
            } else {
                self.finish_special_node(node_id);
            }
        } else if file_type.is_file() {
            self.finish_file_like_node(node_id, symlink_metadata.len());
        } else {
            self.finish_special_node(node_id);
        }

        Ok(())
    }

    fn scan_directory(
        &mut self,
        node_id: NodeId,
        depth: usize,
        path: &Path,
    ) -> Result<(), ScanFailure> {
        self.stats.directories_scanned += 1;
        self.node_mut(node_id).scan_state = NodeScanState::Scanning;

        if let Some(max_depth) = self.options.max_depth {
            if depth >= max_depth {
                self.complete_directory(node_id, false);
                return Ok(());
            }
        }

        let read_dir = match fs::read_dir(path) {
            Ok(entries) => entries,
            Err(error) => {
                self.record_error(Some(node_id), path.to_path_buf(), &error);
                self.node_mut(node_id).scan_state = NodeScanState::Error;
                self.emit_directory_completed(node_id);
                return Ok(());
            }
        };

        for entry in read_dir {
            if self.cancellation.is_cancelled() {
                self.complete_directory(node_id, true);
                return Ok(());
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
                    self.record_error(Some(node_id), child_path.clone(), &error);
                    continue;
                }
            };

            if self.options.follow_symlinks
                && child_metadata.file_type().is_symlink()
                && matches!(fs::metadata(&child_path), Ok(metadata) if metadata.is_dir())
            {
                match child_path.canonicalize() {
                    Ok(canonical) if self.visited_directories.contains(&canonical) => {
                        self.record_custom_error(
                            Some(node_id),
                            child_path.clone(),
                            ScanErrorKind::LoopDetected,
                            "symlink loop detected",
                        );
                        continue;
                    }
                    Ok(canonical) => {
                        self.visited_directories.insert(canonical);
                    }
                    Err(error) => {
                        self.record_error(Some(node_id), child_path.clone(), &error);
                        continue;
                    }
                }
            }

            let child_id = self.push_node(node_id, child_path.clone(), child_name, &child_metadata);
            self.scan_existing_node(child_id, depth + 1)?;
            self.attach_child(node_id, child_id);
            self.emit_progress(Some(child_path));
        }

        self.complete_directory(node_id, false);
        Ok(())
    }

    fn finish_file_like_node(&mut self, node_id: NodeId, bytes: u64) {
        let node = self.node_mut(node_id);
        node.apparent_bytes = bytes;
        node.file_count = 1;
        node.scan_state = NodeScanState::Complete;
        self.stats.files_scanned += 1;
        self.stats.apparent_bytes += bytes;
        self.emit_node_updated(node_id);
    }

    fn finish_special_node(&mut self, node_id: NodeId) {
        self.node_mut(node_id).scan_state = NodeScanState::Complete;
        self.emit_node_updated(node_id);
    }

    fn complete_directory(&mut self, node_id: NodeId, cancelled: bool) {
        let has_errors = !self.node(node_id).errors.is_empty();
        self.node_mut(node_id).scan_state = if cancelled || has_errors {
            NodeScanState::Partial
        } else {
            NodeScanState::Complete
        };
        self.emit_node_updated(node_id);
        self.emit_directory_completed(node_id);
    }

    fn attach_child(&mut self, parent_id: NodeId, child_id: NodeId) {
        let child = self.node(child_id).clone();
        let parent = self.node_mut(parent_id);
        parent.children.push(child_id);
        parent.child_count = parent.children.len() as u64;
        parent.apparent_bytes += child.apparent_bytes;
        parent.file_count += child.file_count;
        if child.kind == NodeKind::Directory {
            parent.directory_count += 1 + child.directory_count;
        } else {
            parent.directory_count += child.directory_count;
        }
        self.emit_node_updated(parent_id);
    }

    fn push_node(
        &mut self,
        parent_id: NodeId,
        path: PathBuf,
        name: String,
        metadata: &fs::Metadata,
    ) -> NodeId {
        let node_id = NodeId(self.nodes.len() as u32);
        let node = Self::node_from_metadata(node_id, Some(parent_id), path, name, metadata, None);
        self.nodes.push(node.clone());
        self.sink.emit(ScanEvent::NodeDiscovered {
            scan_id: self.scan_id.clone(),
            node,
        });
        node_id
    }

    fn emit_node_updated(&self, node_id: NodeId) {
        let node = self.node(node_id);
        self.sink.emit(ScanEvent::NodeUpdated {
            scan_id: self.scan_id.clone(),
            node_id,
            apparent_bytes: node.apparent_bytes,
            physical_bytes: node.physical_bytes,
            file_count: node.file_count,
            directory_count: node.directory_count,
            child_count: node.child_count,
        });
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

    fn emit_progress(&self, current_path: Option<PathBuf>) {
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
