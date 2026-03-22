pub mod handler;
pub mod menu;

use std::{sync::Mutex, thread, time::Duration};

use tauri::{App, AppHandle, Manager};

use crate::monitor::system_info::{collect_system_info, NetworkMonitorState};

use self::menu::{build_tray_menu, TrayMenu, TRAY_ID};

const TRAY_UPDATE_INTERVAL_SECS: u64 = 5;

pub fn setup(app: &App) -> tauri::Result<()> {
    let tray_menu = build_tray_menu(app)?;
    let initial_info = collect_system_info(app.state::<Mutex<NetworkMonitorState>>().inner());
    tray_menu.update_status(&initial_info)?;

    let mut tray_builder = tauri::tray::TrayIconBuilder::with_id(TRAY_ID)
        .menu(&tray_menu.menu)
        .tooltip("CachePilot")
        .show_menu_on_left_click(false);

    if let Some(icon) = app.default_window_icon().cloned() {
        tray_builder = tray_builder.icon(icon);
    }

    #[cfg(target_os = "macos")]
    {
        tray_builder = tray_builder.icon_as_template(true);
    }

    tray_builder.build(app)?;
    spawn_status_updater(app.handle().clone(), tray_menu);

    Ok(())
}

pub fn notify_scan_complete(app: &AppHandle, total_files: u64, total_size: u64) {
    let body = format!(
        "发现 {} 个项目，可释放 {}。",
        total_files,
        format_bytes(total_size)
    );

    show_notification(app, "扫描完成", &body);
}

pub fn notify_clean_complete(app: &AppHandle, cleaned_files: u64, cleaned_size: u64) {
    let body = format!(
        "已清理 {} 个文件，释放 {}。",
        cleaned_files,
        format_bytes(cleaned_size)
    );

    show_notification(app, "清理完成", &body);
}

fn spawn_status_updater(app: AppHandle, tray_menu: TrayMenu<tauri::Wry>) {
    thread::spawn(move || loop {
        let info = collect_system_info(app.state::<Mutex<NetworkMonitorState>>().inner());
        let _ = tray_menu.update_status(&info);
        thread::sleep(Duration::from_secs(TRAY_UPDATE_INTERVAL_SECS));
    });
}

fn format_bytes(bytes: u64) -> String {
    if bytes == 0 {
        return "0 B".into();
    }

    let units = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit_index = 0_usize;

    while value >= 1024.0 && unit_index < units.len() - 1 {
        value /= 1024.0;
        unit_index += 1;
    }

    if unit_index == 0 {
        format!("{value:.0} {}", units[unit_index])
    } else {
        format!("{value:.1} {}", units[unit_index])
    }
}

fn show_notification(_app: &AppHandle, title: &str, body: &str) {
    let script = format!(
        "display notification \"{}\" with title \"{}\"",
        escape_applescript(body),
        escape_applescript(title)
    );

    let _ = std::process::Command::new("osascript")
        .arg("-e")
        .arg(script)
        .spawn();
}

fn escape_applescript(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}
