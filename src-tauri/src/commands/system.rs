use crate::models::SystemInfoData;
use crate::monitor::{collect_system_info_with_state, MonitorState};
use std::path::Path;
use std::process::Command;
use std::sync::Mutex;
use tauri::State;

#[tauri::command]
pub fn get_system_info(state: State<'_, Mutex<MonitorState>>) -> SystemInfoData {
    let monitor_state = state.inner().lock().unwrap();
    collect_system_info_with_state(&monitor_state.system, &monitor_state.network)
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
