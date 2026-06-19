use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, Mutex},
};

use fathom_core::{
    CancellationToken, FnEventSink, ScanEvent, ScanEventSink, ScanOptions, ScanResult, scan_path,
};
use tauri::{AppHandle, Emitter};

#[derive(Clone, Default)]
pub struct ScanSessionManager {
    inner: Arc<Mutex<HashMap<String, CancellationToken>>>,
}

impl ScanSessionManager {
    pub fn start_scan(&self, app: AppHandle, request: super::commands::StartScanRequest) -> String {
        let scan_id = uuid::Uuid::new_v4().to_string();
        let cancellation = CancellationToken::new();
        self.inner
            .lock()
            .expect("scan session lock poisoned")
            .insert(scan_id.clone(), cancellation.clone());

        let sessions = self.clone();
        let scan_id_for_task = scan_id.clone();
        tauri::async_runtime::spawn(async move {
            let sink: Arc<dyn ScanEventSink> = Arc::new(FnEventSink::new({
                let app = app.clone();
                move |event: ScanEvent| {
                    let name = match event {
                        ScanEvent::ScanStarted { .. } => "scan://started",
                        ScanEvent::ScanCompleted { .. } => return,
                        ScanEvent::ScanCancelled { .. } => return,
                        ScanEvent::ScanFailed { .. } => return,
                        _ => "scan://batch",
                    };
                    let _ = app.emit(name, &event);
                }
            }));

            let options = ScanOptions {
                root_path: PathBuf::from(request.root_path),
                follow_symlinks: request.follow_symlinks,
                include_hidden: request.include_hidden,
                stay_on_same_filesystem: request.stay_on_same_filesystem,
                max_depth: None,
                calculate_physical_size: request.calculate_physical_size,
            };

            match scan_path(scan_id_for_task.clone(), options, cancellation, sink) {
                Ok(result) => emit_result(&app, &result),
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
            Some(token) => {
                token.cancel();
                Ok(())
            }
            None => Err(format!("scan session not found: {scan_id}")),
        }
    }

    fn finish(&self, scan_id: &str) {
        if let Ok(mut sessions) = self.inner.lock() {
            sessions.remove(scan_id);
        }
    }
}

fn emit_result(app: &AppHandle, result: &ScanResult) {
    let event_name = match result.status {
        fathom_core::ScanStatus::Cancelled => "scan://cancelled",
        _ => "scan://completed",
    };
    let _ = app.emit(event_name, result);
}
