use tauri::{
    menu::MenuEvent,
    tray::{MouseButton, MouseButtonState, TrayIconEvent},
    AppHandle, Emitter, Manager, Runtime,
};

use super::menu::{MENU_ID_QUICK_CLEAN, MENU_ID_QUICK_SCAN, MENU_ID_QUIT, MENU_ID_SHOW_WINDOW};

pub fn handle_menu_event<R: Runtime>(app: &AppHandle<R>, event: MenuEvent) {
    match event.id().as_ref() {
        MENU_ID_QUICK_SCAN => {
            let _ = app.emit("tray:quick-scan", ());
        }
        MENU_ID_QUICK_CLEAN => {
            let _ = app.emit("tray:quick-clean", ());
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
