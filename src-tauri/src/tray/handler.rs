use tauri::{
    menu::MenuEvent,
    tray::{MouseButton, MouseButtonState, TrayIconEvent},
    AppHandle, Emitter, Manager, Runtime,
};

use crate::monitor::is_scanning_or_cleaning;

use super::menu::{MENU_ID_QUICK_CLEAN, MENU_ID_QUICK_SCAN, MENU_ID_QUIT, MENU_ID_SHOW_WINDOW, MENU_ID_AUTOSTART};
use super::notify_error;

pub fn handle_menu_event<R: Runtime>(app: &AppHandle<R>, event: MenuEvent) {
    match event.id().as_ref() {
        MENU_ID_QUICK_SCAN => {
            if is_scanning_or_cleaning() {
                notify_error(app, "操作进行中", "当前有扫描或清理任务正在进行，请稍后再试");
                return;
            }
            let _ = app.emit("tray:quick-scan", ());
        }
        MENU_ID_QUICK_CLEAN => {
            if is_scanning_or_cleaning() {
                notify_error(app, "操作进行中", "当前有扫描或清理任务正在进行，请稍后再试");
                return;
            }
            let _ = app.emit("tray:quick-clean", ());
        }
        MENU_ID_AUTOSTART => {
            toggle_autostart(app);
        }
        MENU_ID_SHOW_WINDOW => {
            let _ = show_main_window(app);
        }
        MENU_ID_QUIT => app.exit(0),
        _ => {}
    }
}

pub fn handle_tray_event<R: Runtime>(app: &AppHandle<R>, event: TrayIconEvent) {
    if let TrayIconEvent::Click {
        button: MouseButton::Left,
        button_state: MouseButtonState::Up,
        ..
    } = event
    {
        let _ = show_main_window(app);
    }
}

pub fn show_main_window<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window("main") {
        window.show()?;
        window.unminimize()?;
        window.set_focus()?;
    }

    Ok(())
}

/// 切换开机自启动状态
fn toggle_autostart<R: Runtime>(app: &AppHandle<R>) {
    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        
        let _bundle_id = "com.cachepilot.app";
        
        // 检查当前状态
        let current_status = Command::new("osascript")
            .arg("-e")
            .arg(format!("tell application \"System Events\" to get the name of every login item"))
            .output()
            .map(|output| {
                String::from_utf8_lossy(&output.stdout).contains("CachePilot")
            })
            .unwrap_or(false);
        
        if current_status {
            // 禁用开机自启动
            let _ = Command::new("osascript")
                .arg("-e")
                .arg(format!("tell application \"System Events\" to delete login item \"CachePilot\""))
                .status();
            notify_error(app, "开机自启动", "已关闭开机自启动");
        } else {
            // 启用开机自启动
            let app_path = std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|p| p.to_path_buf()))
                .and_then(|p| p.parent().map(|p| p.to_path_buf()))
                .map(|p| p.join("CachePilot.app"))
                .and_then(|p| p.into_os_string().into_string().ok())
                .unwrap_or_else(|| "/Applications/CachePilot.app".to_string());
            
            let _ = Command::new("osascript")
                .arg("-e")
                .arg(format!("tell application \"System Events\" to make login item at end with properties {{path:\"{}\", hidden:false}}", app_path))
                .status();
            notify_error(app, "开机自启动", "已开启开机自启动");
        }
    }
    
    #[cfg(not(target_os = "macos"))]
    {
        notify_error(app, "开机自启动", "此功能暂不支持当前系统");
    }
}
