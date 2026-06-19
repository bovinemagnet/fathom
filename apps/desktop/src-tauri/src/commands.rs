use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State};

use fathom_core::ScanResult;

use crate::{platform_actions, scan_sessions::ScanSessionManager};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartScanRequest {
    pub root_path: String,
    pub follow_symlinks: bool,
    pub include_hidden: bool,
    pub stay_on_same_filesystem: bool,
    pub calculate_physical_size: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartScanResponse {
    pub scan_id: String,
}

pub use crate::platform_actions::VolumeSummary;

#[tauri::command]
pub async fn start_scan(
    request: StartScanRequest,
    app: AppHandle,
    state: State<'_, ScanSessionManager>,
) -> Result<StartScanResponse, String> {
    let scan_id = state.start_scan(app, request);
    Ok(StartScanResponse { scan_id })
}

#[tauri::command]
pub async fn cancel_scan(
    scan_id: String,
    state: State<'_, ScanSessionManager>,
) -> Result<(), String> {
    state.cancel_scan(&scan_id)
}

#[tauri::command]
pub async fn get_scan_snapshot(
    scan_id: String,
    state: State<'_, ScanSessionManager>,
) -> Result<ScanResult, String> {
    state.get_scan_snapshot(&scan_id)
}

#[tauri::command]
pub async fn choose_folder() -> Result<Option<String>, String> {
    platform_actions::choose_folder()
}

#[tauri::command]
pub async fn reveal_in_file_manager(path: String) -> Result<(), String> {
    platform_actions::reveal_in_file_manager(&path)
}

#[tauri::command]
pub async fn open_path(path: String) -> Result<(), String> {
    platform_actions::open_path(&path)
}

#[tauri::command]
pub async fn list_volumes() -> Result<Vec<VolumeSummary>, String> {
    Ok(platform_actions::list_volumes())
}
