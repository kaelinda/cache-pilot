use crate::models::SystemInfoData;
use crate::monitor::system_info::collect_system_info;
use std::path::Path;
use std::process::Command;

#[tauri::command]
pub fn get_system_info() -> SystemInfoData {
    collect_system_info()
}

#[tauri::command]
pub fn show_in_finder(path: String) -> Result<(), String> {
    let p = Path::new(&path);
    if !p.exists() {
        return Err(format!("路径不存在: {}", path));
    }
    Command::new("open")
        .arg("-R")
        .arg(&path)
        .spawn()
        .map_err(|e| format!("无法打开 Finder: {}", e))?;
    Ok(())
}
