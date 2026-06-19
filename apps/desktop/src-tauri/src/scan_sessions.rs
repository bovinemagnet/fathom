use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        mpsc::{self, RecvTimeoutError},
    },
    thread,
    time::Duration,
};

use fathom_core::{
    CancellationToken, FnEventSink, NodeScanState, ScanEvent, ScanEventSink, ScanOptions,
    ScanResult, ScanStats, ScanStatus, scan_path,
};
use tauri::{AppHandle, Emitter};

const EVENT_BATCH_INTERVAL: Duration = Duration::from_millis(100);

#[derive(Clone, Default)]
pub struct ScanSessionManager {
    inner: Arc<Mutex<HashMap<String, ScanSession>>>,
}

struct ScanSession {
    cancellation: CancellationToken,
    snapshot: Option<ScanResult>,
    active: bool,
}

impl ScanSessionManager {
    pub fn start_scan(&self, app: AppHandle, request: super::commands::StartScanRequest) -> String {
        let scan_id = uuid::Uuid::new_v4().to_string();
        let cancellation = CancellationToken::new();
        self.inner
            .lock()
            .expect("scan session lock poisoned")
            .insert(
                scan_id.clone(),
                ScanSession {
                    cancellation: cancellation.clone(),
                    snapshot: None,
                    active: true,
                },
            );

        let sessions = self.clone();
        let scan_id_for_task = scan_id.clone();
        thread::spawn(move || {
            let (event_tx, event_rx) = mpsc::channel::<ScanEvent>();
            let app_for_events = app.clone();
            let sessions_for_events = sessions.clone();
            let scan_id_for_events = scan_id_for_task.clone();
            let event_flusher = thread::spawn(move || {
                flush_scan_events(
                    app_for_events,
                    event_rx,
                    sessions_for_events,
                    scan_id_for_events,
                );
            });

            let sink: Arc<dyn ScanEventSink> =
                Arc::new(FnEventSink::new(move |event: ScanEvent| {
                    let _ = event_tx.send(event);
                }));

            let options = ScanOptions {
                root_path: PathBuf::from(request.root_path),
                follow_symlinks: request.follow_symlinks,
                include_hidden: request.include_hidden,
                stay_on_same_filesystem: request.stay_on_same_filesystem,
                max_depth: None,
                calculate_physical_size: request.calculate_physical_size,
            };

            let scan_result = scan_path(scan_id_for_task.clone(), options, cancellation, sink);
            let _ = event_flusher.join();

            match scan_result {
                Ok(result) => {
                    sessions.store_final_result(&scan_id_for_task, result.clone());
                    emit_result(&app, &result);
                }
                Err(failure) => {
                    let _ = app.emit("scan://failed", &failure);
                }
            }

            sessions.finish(&scan_id_for_task);
        });

        scan_id
    }

    pub fn cancel_scan(&self, scan_id: &str) -> Result<(), String> {
        let sessions = self
            .inner
            .lock()
            .map_err(|_| "scan session lock poisoned")?;
        match sessions.get(scan_id) {
            Some(session) if session.active => {
                session.cancellation.cancel();
                Ok(())
            }
            Some(_) => Err(format!("scan session is not running: {scan_id}")),
            None => Err(format!("scan session not found: {scan_id}")),
        }
    }

    pub fn get_scan_snapshot(&self, scan_id: &str) -> Result<ScanResult, String> {
        self.inner
            .lock()
            .map_err(|_| "scan session lock poisoned")?
            .get(scan_id)
            .and_then(|session| session.snapshot.clone())
            .ok_or_else(|| format!("scan snapshot not found: {scan_id}"))
    }

    fn finish(&self, scan_id: &str) {
        if let Ok(mut sessions) = self.inner.lock() {
            if let Some(session) = sessions.get_mut(scan_id) {
                session.active = false;
            }
        }
    }

    fn store_final_result(&self, scan_id: &str, result: ScanResult) {
        if let Ok(mut sessions) = self.inner.lock() {
            if let Some(session) = sessions.get_mut(scan_id) {
                session.snapshot = Some(result);
            }
        }
    }
}

fn flush_scan_events(
    app: AppHandle,
    event_rx: mpsc::Receiver<ScanEvent>,
    sessions: ScanSessionManager,
    scan_id: String,
) {
    let mut pending = Vec::new();

    loop {
        match event_rx.recv_timeout(EVENT_BATCH_INTERVAL) {
            Ok(event) => match event {
                ScanEvent::ScanStarted { .. } => {
                    sessions.reduce_event(&scan_id, &event);
                    flush_pending_events(&app, &mut pending);
                    let _ = app.emit("scan://started", &event);
                }
                ScanEvent::ScanCompleted { .. }
                | ScanEvent::ScanCancelled { .. }
                | ScanEvent::ScanFailed { .. } => {}
                event => {
                    sessions.reduce_event(&scan_id, &event);
                    pending.push(event);
                }
            },
            Err(RecvTimeoutError::Timeout) => {
                flush_pending_events(&app, &mut pending);
            }
            Err(RecvTimeoutError::Disconnected) => {
                flush_pending_events(&app, &mut pending);
                break;
            }
        }
    }
}

impl ScanSessionManager {
    fn reduce_event(&self, scan_id: &str, event: &ScanEvent) {
        let Ok(mut sessions) = self.inner.lock() else {
            return;
        };
        let Some(session) = sessions.get_mut(scan_id) else {
            return;
        };

        match event {
            ScanEvent::ScanStarted { scan_id, .. } => {
                session.snapshot = Some(ScanResult {
                    scan_id: scan_id.clone(),
                    root_id: fathom_core::NodeId(0),
                    nodes: Vec::new(),
                    stats: ScanStats::default(),
                    errors: Vec::new(),
                    status: ScanStatus::Running,
                });
            }
            ScanEvent::NodeDiscovered { node, .. } => {
                let snapshot = session.snapshot.get_or_insert_with(|| ScanResult {
                    scan_id: scan_id.to_string(),
                    root_id: node.id,
                    nodes: Vec::new(),
                    stats: ScanStats::default(),
                    errors: Vec::new(),
                    status: ScanStatus::Running,
                });
                if node.parent_id.is_none() {
                    snapshot.root_id = node.id;
                }
                set_node(&mut snapshot.nodes, node.clone());
            }
            ScanEvent::NodeUpdated {
                node_id,
                apparent_bytes,
                physical_bytes,
                file_count,
                directory_count,
                child_count,
                ..
            } => {
                if let Some(snapshot) = session.snapshot.as_mut() {
                    if let Some(node) = snapshot.nodes.get_mut(node_id.0 as usize) {
                        node.apparent_bytes = *apparent_bytes;
                        node.physical_bytes = *physical_bytes;
                        node.file_count = *file_count;
                        node.directory_count = *directory_count;
                        node.child_count = *child_count;
                    }
                }
            }
            ScanEvent::DirectoryCompleted {
                node_id,
                apparent_bytes,
                file_count,
                directory_count,
                ..
            } => {
                if let Some(snapshot) = session.snapshot.as_mut() {
                    if let Some(node) = snapshot.nodes.get_mut(node_id.0 as usize) {
                        node.apparent_bytes = *apparent_bytes;
                        node.file_count = *file_count;
                        node.directory_count = *directory_count;
                        node.scan_state = NodeScanState::Complete;
                    }
                }
            }
            ScanEvent::ScanProgress {
                files_scanned,
                directories_scanned,
                apparent_bytes,
                errors,
                ..
            } => {
                if let Some(snapshot) = session.snapshot.as_mut() {
                    snapshot.stats = ScanStats {
                        files_scanned: *files_scanned,
                        directories_scanned: *directories_scanned,
                        apparent_bytes: *apparent_bytes,
                        error_count: *errors,
                    };
                }
            }
            ScanEvent::ScanError { error, .. } => {
                if let Some(snapshot) = session.snapshot.as_mut() {
                    snapshot.errors.push(error.clone());
                }
            }
            _ => {}
        }
    }
}

fn set_node(nodes: &mut Vec<fathom_core::Node>, node: fathom_core::Node) {
    let index = node.id.0 as usize;
    if nodes.len() <= index {
        // Grow with empty placeholders; any gap slots are filled below as their
        // own `NodeDiscovered` events arrive. Cloning `node` into the gaps would
        // leave stale duplicates of the wrong node.
        nodes.resize_with(index + 1, fathom_core::Node::default);
    }
    nodes[index] = node;
}

#[cfg(test)]
mod tests {
    use super::set_node;
    use fathom_core::{Node, NodeId};

    fn node(id: u32, name: &str) -> Node {
        Node {
            id: NodeId(id),
            name: name.to_string(),
            ..Node::default()
        }
    }

    #[test]
    fn set_node_fills_gaps_with_placeholders_not_the_inserted_node() {
        let mut nodes: Vec<Node> = Vec::new();

        // Insert node 0, then jump straight to node 3 (a gap at indices 1 and 2).
        set_node(&mut nodes, node(0, "root"));
        set_node(&mut nodes, node(3, "deep"));

        assert_eq!(nodes.len(), 4);
        assert_eq!(nodes[0].name, "root");
        assert_eq!(nodes[3].name, "deep");
        // Gap slots must be empty placeholders, NOT clones of the inserted node.
        assert_eq!(nodes[1].name, "");
        assert_eq!(nodes[2].name, "");
        assert_eq!(nodes[1].id, NodeId(0));
        assert_eq!(nodes[2].id, NodeId(0));
    }

    #[test]
    fn set_node_overwrites_existing_slot() {
        let mut nodes: Vec<Node> = Vec::new();
        set_node(&mut nodes, node(0, "before"));
        set_node(&mut nodes, node(0, "after"));

        assert_eq!(nodes.len(), 1);
        assert_eq!(nodes[0].name, "after");
    }
}

fn flush_pending_events(app: &AppHandle, pending: &mut Vec<ScanEvent>) {
    if pending.is_empty() {
        return;
    }

    let events = std::mem::take(pending);
    let _ = app.emit("scan://batch", events);
}

fn emit_result(app: &AppHandle, result: &ScanResult) {
    let event_name = match result.status {
        fathom_core::ScanStatus::Cancelled => "scan://cancelled",
        _ => "scan://completed",
    };
    let _ = app.emit(event_name, result);
}
