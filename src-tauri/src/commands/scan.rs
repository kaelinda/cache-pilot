use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, State};
use std::sync::Mutex;
use std::path::Path;

use crate::scanner::engine::run_scan;
use crate::scanner::rules::dir_size;
use crate::models::SubDir;

pub struct ScanState {
    pub cancelled: Arc<AtomicBool>,
}

impl Default for ScanState {
    fn default() -> Self {
        Self {
            cancelled: Arc::new(AtomicBool::new(false)),
        }
    }
}

#[tauri::command]
pub async fn start_scan(
    app: AppHandle,
    scene: String,
    state: State<'_, Mutex<ScanState>>,
) -> Result<(), String> {
    let cancelled = {
        let scan_state = state.lock().map_err(|e| e.to_string())?;
        scan_state.cancelled.store(false, Ordering::Relaxed);
        scan_state.cancelled.clone()
    };

    tokio::task::spawn_blocking(move || {
        run_scan(&app, &scene, cancelled);
    })
    .await
    .map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub fn cancel_scan(state: State<'_, Mutex<ScanState>>) -> Result<(), String> {
    let scan_state = state.lock().map_err(|e| e.to_string())?;
    scan_state.cancelled.store(true, Ordering::Relaxed);
    Ok(())
}

#[tauri::command]
pub async fn scan_subdirs(path: String) -> Result<Vec<SubDir>, String> {
    let parent = Path::new(&path);

    if !parent.exists() {
        return Ok(vec![]);
    }

    let mut subdirs = Vec::new();

    if let Ok(entries) = std::fs::read_dir(parent) {
        for entry in entries.filter_map(|e| e.ok()) {
            if entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                let path = entry.path();
                let (size, file_count) = dir_size(&path);
                let modified_at = entry.metadata()
                    .and_then(|m| m.modified())
                    .map(|t| t.duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs())
                    .unwrap_or(0);

                if size > 0 {
                    subdirs.push(SubDir {
                        name: entry.file_name().to_string_lossy().to_string(),
                        path: path.to_string_lossy().to_string(),
                        size,
                        file_count,
                        modified_at,
                    });
                }
            }
        }
    }

    // 按大小降序排序
    subdirs.sort_by(|a, b| b.size.cmp(&a.size));

    Ok(subdirs)
}
