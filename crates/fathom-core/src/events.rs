use std::{path::PathBuf, sync::Arc};

use serde::{Deserialize, Serialize};

use crate::{
    errors::ScanError,
    model::{Node, NodeId, ScanId, ScanStats},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ScanEvent {
    ScanStarted {
        scan_id: ScanId,
        root_path: PathBuf,
    },
    NodeDiscovered {
        scan_id: ScanId,
        node: Node,
    },
    NodeUpdated {
        scan_id: ScanId,
        node_id: NodeId,
        apparent_bytes: u64,
        physical_bytes: Option<u64>,
        file_count: u64,
        directory_count: u64,
        child_count: u64,
    },
    DirectoryCompleted {
        scan_id: ScanId,
        node_id: NodeId,
        apparent_bytes: u64,
        file_count: u64,
        directory_count: u64,
    },
    ScanProgress {
        scan_id: ScanId,
        files_scanned: u64,
        directories_scanned: u64,
        apparent_bytes: u64,
        errors: u64,
        current_path: Option<PathBuf>,
    },
    ScanError {
        scan_id: ScanId,
        error: ScanError,
    },
    ScanCompleted {
        scan_id: ScanId,
        stats: ScanStats,
    },
    ScanCancelled {
        scan_id: ScanId,
        stats: ScanStats,
    },
    ScanFailed {
        scan_id: ScanId,
        error: ScanError,
    },
}

pub trait ScanEventSink: Send + Sync + 'static {
    fn emit(&self, event: ScanEvent);
}

pub struct FnEventSink<F>
where
    F: Fn(ScanEvent) + Send + Sync + 'static,
{
    callback: F,
}

impl<F> FnEventSink<F>
where
    F: Fn(ScanEvent) + Send + Sync + 'static,
{
    pub fn new(callback: F) -> Self {
        Self { callback }
    }
}

impl<F> ScanEventSink for FnEventSink<F>
where
    F: Fn(ScanEvent) + Send + Sync + 'static,
{
    fn emit(&self, event: ScanEvent) {
        (self.callback)(event);
    }
}

impl<T: ScanEventSink + ?Sized> ScanEventSink for Arc<T> {
    fn emit(&self, event: ScanEvent) {
        (**self).emit(event);
    }
}
