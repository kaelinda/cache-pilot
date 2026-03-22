pub mod handler;
pub mod menu;

use std::{sync::Mutex, thread, time::Duration};

use tauri::{App, AppHandle, Manager, Runtime};

use crate::monitor::{collect_system_info_with_state, MonitorState};

use self::menu::{build_tray_menu, TrayMenu, TRAY_ID};

const TRAY_UPDATE_INTERVAL_SECS: u64 = 5;

pub fn setup(app: &App) -> tauri::Result<()> {
    let tray_menu = build_tray_menu(app)?;
    let monitor_state = app.state::<Mutex<MonitorState>>();
    let initial_info = {
        let state = monitor_state.inner().lock().unwrap();
        collect_system_info_with_state(&state.system, &state.network)
    };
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

pub fn notify_clean_complete(app: &AppHandle, cleaned_files: u64, cleaned_size: u64, failed_files: u64, errors: &[String]) {
    let body = if failed_files > 0 {
        let error_summary = errors.first().map(|e| {
            if e.len() > 50 {
                format!("{}...", &e[..50])
            } else {
                e.clone()
            }
        }).unwrap_or_default();
        
        format!(
            "已清理 {} 个文件，释放 {}。失败 {} 个。\n错误: {}",
            cleaned_files,
            format_bytes(cleaned_size),
            failed_files,
            error_summary
        )
    } else {
        format!(
            "已清理 {} 个文件，释放 {}。",
            cleaned_files,
            format_bytes(cleaned_size)
        )
    };

    show_notification(app, "清理完成", &body);
}

pub fn notify_error<R: Runtime>(app: &AppHandle<R>, title: &str, message: &str) {
    show_notification_with_handle(app, title, message);
}

fn spawn_status_updater(app: AppHandle, tray_menu: TrayMenu<tauri::Wry>) {
    thread::spawn(move || loop {
        let monitor_state = app.state::<Mutex<MonitorState>>();
        let info = {
            let state = monitor_state.inner().lock().unwrap();
            collect_system_info_with_state(&state.system, &state.network)
        };
        let progress = {
            let state = monitor_state.inner().lock().unwrap();
            let x = state.progress.lock().unwrap().clone(); x
        };
        let _ = tray_menu.update_status(&info);
        let _ = tray_menu.update_progress(&progress);
        
        // 更新托盘 tooltip 显示当前状态
        if let Some(tray) = app.tray_by_id(TRAY_ID) {
            let tooltip = match progress.operation {
                crate::monitor::OperationType::Idle => {
                    format!("CachePilot\nCPU: {:.0}% | 内存: {:.0}%", 
                        info.cpu.usage,
                        info.memory.usage_percent
                    )
                }
                crate::monitor::OperationType::Scanning => {
                    format!("CachePilot\n🔍 扫描中 {:.0}%", progress.progress)
                }
                crate::monitor::OperationType::Cleaning => {
                    format!("CachePilot\n🗑️ 清理中 {:.0}%", progress.progress)
                }
            };
            let _ = tray.set_tooltip(Some(&tooltip));
        }
        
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

fn show_notification_with_handle<R: Runtime>(_app: &AppHandle<R>, title: &str, body: &str) {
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
