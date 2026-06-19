use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::errors::ScanError;

pub type ScanId = String;

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord,
)]
pub struct NodeId(pub u32);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanOptions {
    pub root_path: PathBuf,
    pub follow_symlinks: bool,
    pub include_hidden: bool,
    pub stay_on_same_filesystem: bool,
    pub max_depth: Option<usize>,
    pub calculate_physical_size: bool,
}

impl ScanOptions {
    pub fn new(root_path: PathBuf) -> Self {
        Self {
            root_path,
            follow_symlinks: false,
            include_hidden: true,
            stay_on_same_filesystem: false,
            max_depth: None,
            calculate_physical_size: false,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScanStats {
    pub files_scanned: u64,
    pub directories_scanned: u64,
    pub apparent_bytes: u64,
    pub error_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ScanStatus {
    Pending,
    Running,
    Cancelling,
    Cancelled,
    Completed,
    CompletedWithErrors,
    Failed,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum NodeKind {
    File,
    Directory,
    Symlink,
    Junction,
    MountPoint,
    Special,
    #[default]
    Unknown,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum NodeScanState {
    #[default]
    Pending,
    Scanning,
    Complete,
    Partial,
    Error,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Node {
    pub id: NodeId,
    pub parent_id: Option<NodeId>,
    pub name: String,
    pub path: PathBuf,
    pub kind: NodeKind,
    pub apparent_bytes: u64,
    pub physical_bytes: Option<u64>,
    pub file_count: u64,
    pub directory_count: u64,
    pub child_count: u64,
    pub children: Vec<NodeId>,
    pub extension: Option<String>,
    pub modified_at: Option<u64>,
    pub scan_state: NodeScanState,
    pub errors: Vec<ScanError>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanResult {
    pub scan_id: ScanId,
    pub root_id: NodeId,
    pub nodes: Vec<Node>,
    pub stats: ScanStats,
    pub errors: Vec<ScanError>,
    pub status: ScanStatus,
}
