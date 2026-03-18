use tauri::AppHandle;

use crate::cleaner::engine::run_clean;

#[tauri::command]
pub async fn start_clean(
    app: AppHandle,
    rule_ids: Vec<String>,
    move_to_trash: bool,
) -> Result<(), String> {
    // For now, rule_ids contain the paths directly
    // In a full implementation, we'd look up the actual paths from the scan results
    let paths = rule_ids;

    tokio::task::spawn_blocking(move || {
        run_clean(&app, paths, move_to_trash);
    })
    .await
    .map_err(|e| e.to_string())?;

    Ok(())
}
