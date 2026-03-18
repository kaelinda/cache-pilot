use sysinfo::{Disks, Networks, System};

use crate::models::{CpuInfo, DiskInfo, MemoryInfo, NetworkInfo, SystemInfoData};

pub fn collect_system_info() -> SystemInfoData {
    let mut sys = System::new_all();
    sys.refresh_all();

    // CPU
    let cpu_usage = sys.global_cpu_usage() as f64;
    let cpu_name = sys
        .cpus()
        .first()
        .map(|c| c.brand().to_string())
        .unwrap_or_default();
    let cpu_cores = sys.cpus().len();
    let cpu_freq = sys
        .cpus()
        .first()
        .map(|c| c.frequency())
        .unwrap_or(0);

    let cpu = CpuInfo {
        usage: cpu_usage,
        name: cpu_name,
        cores: cpu_cores,
        frequency: cpu_freq,
    };

    // Memory
    let total_mem = sys.total_memory();
    let used_mem = sys.used_memory();
    let available_mem = sys.available_memory();
    let mem_percent = if total_mem > 0 {
        (used_mem as f64 / total_mem as f64) * 100.0
    } else {
        0.0
    };

    let memory = MemoryInfo {
        total: total_mem,
        used: used_mem,
        available: available_mem,
        usage_percent: mem_percent,
    };

    // Disks
    let disk_list = Disks::new_with_refreshed_list();
    let disks: Vec<DiskInfo> = disk_list
        .iter()
        .map(|d| {
            let total = d.total_space();
            let available = d.available_space();
            let used = total.saturating_sub(available);
            let percent = if total > 0 {
                (used as f64 / total as f64) * 100.0
            } else {
                0.0
            };
            DiskInfo {
                name: d.name().to_string_lossy().to_string(),
                mount_point: d.mount_point().to_string_lossy().to_string(),
                total,
                used,
                available,
                usage_percent: percent,
                file_system: d.file_system().to_string_lossy().to_string(),
            }
        })
        .collect();

    // Networks
    let net_list = Networks::new_with_refreshed_list();
    let networks: Vec<NetworkInfo> = net_list
        .iter()
        .filter(|(name, _)| !name.starts_with("lo"))
        .map(|(name, data)| NetworkInfo {
            interface: name.clone(),
            received: data.total_received(),
            transmitted: data.total_transmitted(),
        })
        .collect();

    // System info
    let hostname = System::host_name().unwrap_or_default();
    let os_name = System::name().unwrap_or_default();
    let os_version = System::os_version().unwrap_or_default();
    let kernel_version = System::kernel_version().unwrap_or_default();
    let uptime = System::uptime();

    SystemInfoData {
        hostname,
        os_name,
        os_version,
        kernel_version,
        uptime,
        cpu,
        memory,
        disks,
        networks,
    }
}
