mod commands;
mod platform_actions;
mod scan_sessions;
mod settings;
mod snapshots;

use commands::{
    cancel_scan, choose_folder, delete_snapshot, export_scan, get_scan_snapshot, list_snapshots,
    list_volumes, load_snapshot, open_path, reveal_in_file_manager, save_snapshot, start_scan,
};
use scan_sessions::ScanSessionManager;

fn main() {
    tauri::Builder::default()
        .manage(ScanSessionManager::default())
        .invoke_handler(tauri::generate_handler![
            start_scan,
            cancel_scan,
            get_scan_snapshot,
            choose_folder,
            reveal_in_file_manager,
            open_path,
            list_volumes,
            export_scan,
            save_snapshot,
            list_snapshots,
            load_snapshot,
            delete_snapshot
        ])
        .run(tauri::generate_context!())
        .expect("failed to run Fathom desktop app");
}
