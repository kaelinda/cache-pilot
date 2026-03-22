use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;
use tauri::{AppHandle, Emitter};

use crate::models::{ScanProgress, ScanResult};
use crate::monitor::set_scanning;
use crate::scanner::rules::{get_scene_rules, scan_group_def};
use crate::tray;

pub fn run_scan(app: &AppHandle, scene: &str, cancelled: Arc<AtomicBool>) {
    set_scanning(true);
    
    let start = Instant::now();
    let scene_rules = get_scene_rules(scene);
    let group_defs = scene_rules.get_rule_groups();
    let total_groups = group_defs.len();
    let mut scanned_groups: u64 = 0;
    let mut result_groups = Vec::new();

    for group_def in &group_defs {
        if cancelled.load(Ordering::Relaxed) {
            set_scanning(false);
            return;
        }

        // Emit progress
        let _ = app.emit(
            "scan:progress",
            ScanProgress {
                phase: format!("扫描 {}", group_def.name),
                current_path: group_def
                    .rules
                    .first()
                    .map(|r| r.paths.first().cloned().unwrap_or_default())
                    .unwrap_or_default(),
                scanned_items: scanned_groups,
                total_size: result_groups
                    .iter()
                    .map(|g: &crate::models::RuleGroup| g.total_size)
                    .sum(),
                progress: (scanned_groups as f64 / total_groups as f64) * 100.0,
                groups_found: result_groups.len() as u64,
            },
        );

        if let Some(group) = scan_group_def(group_def) {
            result_groups.push(group);
        }

        scanned_groups += 1;
    }

    let total_size = result_groups.iter().map(|g| g.total_size).sum();
    let total_files = result_groups.iter().map(|g| g.total_files).sum();
    let duration = start.elapsed().as_millis() as u64;

    let _ = app.emit(
        "scan:complete",
        ScanResult {
            groups: result_groups,
            total_size,
            total_files,
            scan_duration: duration,
        },
    );

    set_scanning(false);
    tray::notify_scan_complete(app, total_files, total_size);
}
