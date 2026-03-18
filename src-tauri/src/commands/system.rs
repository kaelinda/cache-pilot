use crate::models::SystemInfoData;
use crate::monitor::system_info::collect_system_info;

#[tauri::command]
pub fn get_system_info() -> SystemInfoData {
    collect_system_info()
}
