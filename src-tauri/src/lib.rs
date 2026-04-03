mod commands;
mod models;
mod monitor;
mod scanner;
mod cleaner;
mod tray;

use commands::scan::ScanState;
use std::sync::Mutex;
use monitor::MonitorState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(Mutex::new(ScanState::default()))
        .manage(Mutex::new(MonitorState::default()))
        .setup(|app| {
            tray::setup(app)?;
            Ok(())
        })
        .on_menu_event(tray::handler::handle_menu_event)
        .on_tray_icon_event(|app, event| tray::handler::handle_tray_event(app, event))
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
