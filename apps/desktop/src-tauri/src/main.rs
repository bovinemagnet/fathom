mod commands;
mod platform_actions;
mod scan_sessions;
mod settings;

use commands::{cancel_scan, list_volumes, open_path, reveal_in_file_manager, start_scan};
use scan_sessions::ScanSessionManager;

fn main() {
    tauri::Builder::default()
        .manage(ScanSessionManager::default())
        .invoke_handler(tauri::generate_handler![
            start_scan,
            cancel_scan,
            reveal_in_file_manager,
            open_path,
            list_volumes
        ])
        .run(tauri::generate_context!())
        .expect("failed to run Fathom desktop app");
}
