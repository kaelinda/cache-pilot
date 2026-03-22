use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    Manager, Runtime,
};

use crate::{
    models::SystemInfoData,
    monitor::{is_scanning_or_cleaning, format_bytes_per_second},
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
    pub disk_item: MenuItem<R>,
    pub status_item: MenuItem<R>,
    pub quick_scan_item: MenuItem<R>,
    pub quick_clean_item: MenuItem<R>,
}

impl<R: Runtime> TrayMenu<R> {
    pub fn update_status(&self, info: &SystemInfoData) -> tauri::Result<()> {
        let (cpu_memory_text, network_text, disk_text) = status_labels(info);
        self.cpu_memory_item.set_text(cpu_memory_text)?;
        self.network_item.set_text(network_text)?;
        self.disk_item.set_text(disk_text)?;
        
        // 更新菜单项状态（扫描/清理中禁用）
        let is_busy = is_scanning_or_cleaning();
        self.quick_scan_item.set_enabled(!is_busy)?;
        self.quick_clean_item.set_enabled(!is_busy)?;
        
        // 更新状态显示
        let status_text = if is_busy {
            "⏳ 正在处理..."
        } else {
            "✅ 就绪"
        };
        self.status_item.set_text(status_text)?;
        
        Ok(())
    }
}

pub fn build_tray_menu<R: Runtime, M: Manager<R>>(manager: &M) -> tauri::Result<TrayMenu<R>> {
    let status_title = MenuItem::new(manager, "📊 系统状态", false, None::<&str>)?;
    let cpu_memory_item = MenuItem::new(manager, "CPU: --%  内存: --/-- GB", false, None::<&str>)?;
    let network_item = MenuItem::new(manager, "网络: ↑ 0 B/s  ↓ 0 B/s", false, None::<&str>)?;
    let disk_item = MenuItem::new(manager, "磁盘: -- GB 可用", false, None::<&str>)?;

    let status_item = MenuItem::new(manager, "✅ 就绪", false, None::<&str>)?;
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
            &disk_item,
            &PredefinedMenuItem::separator(manager)?,
            &status_item,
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
        disk_item,
        status_item,
        quick_scan_item,
        quick_clean_item,
    })
}

fn status_labels(info: &SystemInfoData) -> (String, String, String) {
    let memory_used_gb = bytes_to_gb(info.memory.used);
    let memory_total_gb = bytes_to_gb(info.memory.total);

    // 获取主磁盘可用空间
    let disk_available = info
        .disks
        .iter()
        .find(|d| d.mount_point == "/")
        .map(|d| d.available)
        .or_else(|| info.disks.first().map(|d| d.available))
        .unwrap_or(0);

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
        format!(
            "磁盘: {:.1} GB 可用",
            bytes_to_gb(disk_available)
        ),
    )
}

fn bytes_to_gb(bytes: u64) -> f64 {
    bytes as f64 / 1024_f64.powi(3)
}
