use std::path::Path;
use std::sync::Mutex;
use std::time::Instant;
use tauri::{AppHandle, Emitter, Manager};
use walkdir::WalkDir;

use crate::models::{CleanProgress, CleanResult};
use crate::monitor::{set_scanning, ProgressState, OperationType, MonitorState};
use crate::scanner::rules::expand_path;
use crate::tray;

pub fn run_clean(
    app: &AppHandle,
    paths: Vec<String>,
    move_to_trash: bool,
) {
    set_scanning(true);
    
    // 设置进度状态为清理中
    if let Some(state) = app.try_state::<Mutex<MonitorState>>() {
        let monitor_state = state.inner().lock().unwrap();
        let mut progress = monitor_state.progress.lock().unwrap();
        *progress = ProgressState {
            operation: OperationType::Cleaning,
            phase: "准备清理...".to_string(),
            progress: 0.0,
            current_size: 0,
            total_files: 0,
        };
    }
    
    let start = Instant::now();
    let mut cleaned_size: u64 = 0;
    let mut cleaned_files: u64 = 0;
    let mut failed_files: u64 = 0;
    let mut errors: Vec<String> = Vec::new();

    // First, collect all files to clean
    let mut all_files: Vec<(String, u64)> = Vec::new();
    for path_str in &paths {
        let expanded = expand_path(path_str);
        let path = Path::new(&expanded);
        if !path.exists() {
            continue;
        }

        for entry in WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
            if entry.file_type().is_file() {
                let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
                all_files.push((entry.path().to_string_lossy().to_string(), size));
            }
        }
    }

    let total_files = all_files.len() as u64;
    let total_size: u64 = all_files.iter().map(|(_, s)| s).sum();
    
    // 更新进度状态的总文件数
    if let Some(state) = app.try_state::<Mutex<MonitorState>>() {
        let monitor_state = state.inner().lock().unwrap();
        let mut progress = monitor_state.progress.lock().unwrap();
        progress.total_files = total_files;
        progress.phase = "清理中...".to_string();
    }

    for (file_path, size) in &all_files {
        let path = Path::new(file_path);

        let success = if move_to_trash {
            trash::delete(path).map_err(|e| e.to_string())
        } else {
            std::fs::remove_file(path).map_err(|e| e.to_string())
        };

        match success {
            Ok(_) => {
                cleaned_size += size;
                cleaned_files += 1;
            }
            Err(e) => {
                failed_files += 1;
                if errors.len() < 10 {
                    errors.push(format!("{}: {}", file_path, e));
                }
            }
        }
        
        // 更新进度状态
        if let Some(state) = app.try_state::<Mutex<MonitorState>>() {
            let monitor_state = state.inner().lock().unwrap();
            let mut progress = monitor_state.progress.lock().unwrap();
            progress.progress = if total_files > 0 {
                ((cleaned_files + failed_files) as f64 / total_files as f64) * 100.0
            } else {
                100.0
            };
            progress.current_size = cleaned_size;
            progress.total_files = cleaned_files + failed_files;
        }

        let _ = app.emit(
            "clean:progress",
            CleanProgress {
                current_file: file_path.clone(),
                cleaned_files,
                total_files,
                cleaned_size,
                total_size,
                progress: if total_files > 0 {
                    ((cleaned_files + failed_files) as f64 / total_files as f64) * 100.0
                } else {
                    100.0
                },
            },
        );
    }

    let duration = start.elapsed().as_millis() as u64;

    let _ = app.emit(
        "clean:complete",
        CleanResult {
            cleaned_size,
            cleaned_files,
            failed_files,
            duration,
            errors: errors.clone(),
        },
    );

    set_scanning(false);
    
    // 重置进度状态
    if let Some(state) = app.try_state::<Mutex<MonitorState>>() {
        let monitor_state = state.inner().lock().unwrap();
        let mut progress = monitor_state.progress.lock().unwrap();
        *progress = ProgressState::default();
    }
    
    tray::notify_clean_complete(app, cleaned_files, cleaned_size, failed_files, &errors);
}
