use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use sysinfo::System;

use super::system_info::NetworkMonitorState;

/// 当前操作类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OperationType {
    #[default]
    Idle,
    Scanning,
    Cleaning,
}

/// 当前进度状态（用于托盘显示）
#[derive(Debug, Clone, Default)]
pub struct ProgressState {
    pub operation: OperationType,
    pub phase: String,
    pub progress: f64,
    pub current_size: u64,
    pub total_files: u64,
}

/// 全局监控状态，复用 System 实例以优化性能
pub struct MonitorState {
    pub system: Mutex<System>,
    pub network: Mutex<NetworkMonitorState>,
    pub progress: Mutex<ProgressState>,
}

impl Default for MonitorState {
    fn default() -> Self {
        let mut sys = System::new_all();
        sys.refresh_all();
        Self {
            system: Mutex::new(sys),
            network: Mutex::new(NetworkMonitorState::default()),
            progress: Mutex::new(ProgressState::default()),
        }
    }
}

/// 全局扫描/清理状态（原子操作，线程安全）
pub static SCAN_CLEAN_STATE: AtomicBool = AtomicBool::new(false);

pub fn is_scanning_or_cleaning() -> bool {
    SCAN_CLEAN_STATE.load(Ordering::Relaxed)
}

pub fn set_scanning(value: bool) {
    SCAN_CLEAN_STATE.store(value, Ordering::Relaxed);
}
