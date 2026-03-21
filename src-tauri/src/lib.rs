mod commands;
mod models;
mod monitor;
mod scanner;
mod cleaner;

use commands::scan::ScanState;
use std::sync::Mutex;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(Mutex::new(ScanState::default()))
        .invoke_handler(tauri::generate_handler![
            commands::system::get_system_info,
            commands::system::show_in_finder,
            commands::scan::start_scan,
            commands::scan::cancel_scan,
            commands::scan::scan_subdirs,
            commands::clean::start_clean,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
