use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, State};
use std::sync::Mutex;

use crate::scanner::engine::run_scan;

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
