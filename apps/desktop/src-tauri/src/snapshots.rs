use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use fathom_core::{ScanResult, ScanStatus};

/// Lightweight metadata for a saved scan, kept in an index for fast listing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotMeta {
    pub id: String,
    pub root_path: String,
    pub saved_at: u64,
    pub apparent_bytes: u64,
    pub file_count: u64,
    pub directory_count: u64,
    pub error_count: u64,
    pub status: ScanStatus,
}

fn meta_from_result(id: String, saved_at: u64, result: &ScanResult) -> SnapshotMeta {
    let root_path = result
        .nodes
        .iter()
        .find(|node| node.id == result.root_id)
        .map(|node| node.path.display().to_string())
        .unwrap_or_default();

    SnapshotMeta {
        id,
        root_path,
        saved_at,
        apparent_bytes: result.stats.apparent_bytes,
        file_count: result.stats.files_scanned,
        directory_count: result.stats.directories_scanned,
        error_count: result.stats.error_count,
        status: result.status.clone(),
    }
}

fn snapshots_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|error| error.to_string())?
        .join("snapshots");
    fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    Ok(dir)
}

fn index_path(dir: &PathBuf) -> PathBuf {
    dir.join("index.json")
}

/// Builds the on-disk path for a snapshot id, rejecting anything that is not a
/// valid UUID. A UUID cannot contain path separators or `..`, so this prevents
/// path traversal via a hostile `id` arriving over the IPC boundary.
fn snapshot_file(dir: &Path, id: &str) -> Result<PathBuf, String> {
    if uuid::Uuid::parse_str(id).is_err() {
        return Err(format!("invalid snapshot id: {id}"));
    }
    Ok(dir.join(format!("{id}.json")))
}

fn read_index(dir: &PathBuf) -> Result<Vec<SnapshotMeta>, String> {
    match fs::read_to_string(index_path(dir)) {
        Ok(raw) => serde_json::from_str(&raw).map_err(|error| error.to_string()),
        Err(_) => Ok(Vec::new()),
    }
}

fn write_index(dir: &PathBuf, index: &[SnapshotMeta]) -> Result<(), String> {
    let raw = serde_json::to_string_pretty(index).map_err(|error| error.to_string())?;
    fs::write(index_path(dir), raw).map_err(|error| error.to_string())
}

pub fn save(app: &AppHandle, result: &ScanResult) -> Result<SnapshotMeta, String> {
    let dir = snapshots_dir(app)?;
    let id = uuid::Uuid::new_v4().to_string();
    let saved_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0);
    let meta = meta_from_result(id.clone(), saved_at, result);

    let raw = serde_json::to_string(result).map_err(|error| error.to_string())?;
    fs::write(snapshot_file(&dir, &id)?, raw).map_err(|error| error.to_string())?;

    let mut index = read_index(&dir)?;
    index.insert(0, meta.clone());
    write_index(&dir, &index)?;
    Ok(meta)
}

pub fn list(app: &AppHandle) -> Result<Vec<SnapshotMeta>, String> {
    read_index(&snapshots_dir(app)?)
}

pub fn load(app: &AppHandle, id: &str) -> Result<ScanResult, String> {
    let dir = snapshots_dir(app)?;
    let raw = fs::read_to_string(snapshot_file(&dir, id)?)
        .map_err(|_| format!("snapshot not found: {id}"))?;
    serde_json::from_str(&raw).map_err(|error| error.to_string())
}

pub fn delete(app: &AppHandle, id: &str) -> Result<(), String> {
    let dir = snapshots_dir(app)?;
    let _ = fs::remove_file(snapshot_file(&dir, id)?);
    let index = read_index(&dir)?
        .into_iter()
        .filter(|meta| meta.id != id)
        .collect::<Vec<_>>();
    write_index(&dir, &index)
}

#[cfg(test)]
mod tests {
    use super::{meta_from_result, snapshot_file};
    use fathom_core::{Node, NodeId, ScanResult, ScanStats, ScanStatus};
    use std::path::Path;

    #[test]
    fn snapshot_file_rejects_path_traversal_ids() {
        let dir = Path::new("/data/snapshots");
        assert!(snapshot_file(dir, "../../etc/passwd").is_err());
        assert!(snapshot_file(dir, "not-a-uuid").is_err());
        assert!(snapshot_file(dir, "../index").is_err());

        let valid = "550e8400-e29b-41d4-a716-446655440000";
        assert_eq!(
            snapshot_file(dir, valid).unwrap(),
            dir.join(format!("{valid}.json"))
        );
    }

    #[test]
    fn meta_is_derived_from_root_node_and_stats() {
        let root = Node {
            id: NodeId(0),
            path: "/tmp/demo".into(),
            ..Node::default()
        };
        let result = ScanResult {
            scan_id: "scan-1".into(),
            root_id: NodeId(0),
            nodes: vec![root],
            stats: ScanStats {
                files_scanned: 3,
                directories_scanned: 2,
                apparent_bytes: 999,
                error_count: 1,
            },
            errors: Vec::new(),
            status: ScanStatus::Completed,
        };

        let meta = meta_from_result("id-1".into(), 42, &result);

        assert_eq!(meta.root_path, "/tmp/demo");
        assert_eq!(meta.saved_at, 42);
        assert_eq!(meta.apparent_bytes, 999);
        assert_eq!(meta.file_count, 3);
        assert_eq!(meta.directory_count, 2);
        assert_eq!(meta.error_count, 1);
        assert_eq!(meta.status, ScanStatus::Completed);
    }
}
