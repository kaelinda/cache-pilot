use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    Manager, Runtime,
};

use crate::{
    models::SystemInfoData,
    monitor::system_info::format_bytes_per_second,
};

pub const TRAY_ID: &str = "cachepilot-tray";
pub const MENU_ID_QUICK_SCAN: &str = "quick-scan";
pub const MENU_ID_QUICK_CLEAN: &str = "quick-clean";
pub const MENU_ID_SHOW_WINDOW: &str = "show-main-window";
pub const MENU_ID_QUIT: &str = "quit";

#[derive(Clone)]
pub struct TrayMenu<R: Runtime> {
    pub menu: Menu<R>,
    pub cpu_memory_item: MenuItem<R>,
    pub network_item: MenuItem<R>,
}

impl<R: Runtime> TrayMenu<R> {
    pub fn update_status(&self, info: &SystemInfoData) -> tauri::Result<()> {
        let (cpu_memory_text, network_text) = status_labels(info);
        self.cpu_memory_item.set_text(cpu_memory_text)?;
        self.network_item.set_text(network_text)?;
        Ok(())
    }
}

pub fn build_tray_menu<R: Runtime, M: Manager<R>>(manager: &M) -> tauri::Result<TrayMenu<R>> {
    let status_title = MenuItem::new(manager, "📊 系统状态", false, None::<&str>)?;
    let cpu_memory_item = MenuItem::new(manager, "CPU: --%  内存: --/-- GB", false, None::<&str>)?;
    let network_item = MenuItem::new(manager, "网络: ↑ 0 B/s  ↓ 0 B/s", false, None::<&str>)?;

    let quick_scan_item = MenuItem::with_id(manager, MENU_ID_QUICK_SCAN, "🔍 快速扫描", true, None::<&str>)?;
    let quick_clean_item = MenuItem::with_id(manager, MENU_ID_QUICK_CLEAN, "🗑️ 一键清理", true, None::<&str>)?;
    let show_window_item =
        MenuItem::with_id(manager, MENU_ID_SHOW_WINDOW, "🖥️ 显示主窗口", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(manager, MENU_ID_QUIT, "❌ 退出", true, None::<&str>)?;

    let menu = Menu::with_items(
        manager,
        &[
            &status_title,
            &cpu_memory_item,
            &network_item,
            &PredefinedMenuItem::separator(manager)?,
            &quick_scan_item,
            &quick_clean_item,
            &PredefinedMenuItem::separator(manager)?,
            &show_window_item,
            &quit_item,
        ],
    )?;

    Ok(TrayMenu {
        menu,
        cpu_memory_item,
        network_item,
    })
}

fn status_labels(info: &SystemInfoData) -> (String, String) {
    let memory_used_gb = bytes_to_gb(info.memory.used);
    let memory_total_gb = bytes_to_gb(info.memory.total);

    (
        format!(
            "CPU: {:.0}%  内存: {:.1}/{:.1} GB",
            info.cpu.usage, memory_used_gb, memory_total_gb
        ),
        format!(
            "网络: ↑ {}  ↓ {}",
            format_bytes_per_second(info.network_speed.upload),
            format_bytes_per_second(info.network_speed.download)
        ),
    )
}

fn bytes_to_gb(bytes: u64) -> f64 {
    bytes as f64 / 1024_f64.powi(3)
}
