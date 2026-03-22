use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use sysinfo::{Disks, Networks, System};

use crate::models::{CpuInfo, DiskInfo, MemoryInfo, NetworkInfo, NetworkSpeed, SystemInfoData};

#[derive(Debug, Clone)]
struct NetworkSnapshot {
    totals: HashMap<String, (u64, u64)>,
    recorded_at: Duration,
}

impl NetworkSnapshot {
    fn new(networks: Vec<NetworkInfo>, recorded_at: Duration) -> Self {
        let totals = networks
            .into_iter()
            .map(|network| (network.interface, (network.received, network.transmitted)))
            .collect();

        Self { totals, recorded_at }
    }
}

#[derive(Debug, Default)]
pub struct NetworkMonitorState {
    last_snapshot: Option<NetworkSnapshot>,
}

pub fn collect_system_info_with_state(
    system: &Mutex<System>,
    network_state: &Mutex<NetworkMonitorState>,
) -> SystemInfoData {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();

    // 复用全局 System 实例，增量刷新
    let mut sys = system.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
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

    let network_speed = {
        let mut monitor = network_state.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let speed = calculate_network_speed(monitor.last_snapshot.as_ref(), &networks, now);
        monitor.last_snapshot = Some(NetworkSnapshot::new(networks.clone(), now));
        speed
    };

    // System info（使用已刷新的 sys 实例）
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
        network_speed,
    }
}

fn calculate_network_speed(
    previous: Option<&NetworkSnapshot>,
    current: &[NetworkInfo],
    current_time: Duration,
) -> NetworkSpeed {
    let Some(previous) = previous else {
        return NetworkSpeed {
            download: 0,
            upload: 0,
        };
    };

    let elapsed = current_time
        .checked_sub(previous.recorded_at)
        .unwrap_or_default()
        .as_secs_f64();

    if elapsed <= f64::EPSILON {
        return NetworkSpeed {
            download: 0,
            upload: 0,
        };
    }

    let (download_delta, upload_delta) = current.iter().fold((0_u64, 0_u64), |acc, network| {
        let previous_totals = previous
            .totals
            .get(&network.interface)
            .copied()
            .unwrap_or_default();

        (
            acc.0 + network.received.saturating_sub(previous_totals.0),
            acc.1 + network.transmitted.saturating_sub(previous_totals.1),
        )
    });

    NetworkSpeed {
        download: (download_delta as f64 / elapsed).round() as u64,
        upload: (upload_delta as f64 / elapsed).round() as u64,
    }
}

pub fn format_bytes_per_second(bytes: u64) -> String {
    if bytes == 0 {
        return "0 B/s".into();
    }

    let units = ["B/s", "KB/s", "MB/s", "GB/s", "TB/s"];
    let mut value = bytes as f64;
    let mut unit_index = 0_usize;

    while value >= 1024.0 && unit_index < units.len() - 1 {
        value /= 1024.0;
        unit_index += 1;
    }

    if unit_index == 0 {
        format!("{value:.0} {}", units[unit_index])
    } else {
        format!("{value:.1} {}", units[unit_index])
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use crate::models::{NetworkInfo, NetworkSpeed};

    use super::{calculate_network_speed, format_bytes_per_second, NetworkSnapshot};

    #[test]
    fn calculates_network_speed_from_snapshot_delta() {
        let previous = NetworkSnapshot::new(
            vec![
                NetworkInfo {
                    interface: "en0".into(),
                    received: 1_024,
                    transmitted: 2_048,
                },
                NetworkInfo {
                    interface: "bridge0".into(),
                    received: 4_096,
                    transmitted: 1_024,
                },
            ],
            Duration::from_secs(10),
        );

        let current = vec![
            NetworkInfo {
                interface: "en0".into(),
                received: 11_264,
                transmitted: 7_168,
            },
            NetworkInfo {
                interface: "bridge0".into(),
                received: 9_216,
                transmitted: 3_584,
            },
        ];

        let speed = calculate_network_speed(Some(&previous), &current, Duration::from_secs(15));

        assert_eq!(
            speed,
            NetworkSpeed {
                download: 3_072,
                upload: 1_536,
            }
        );
    }

    #[test]
    fn returns_zero_network_speed_without_previous_snapshot() {
        let current = vec![NetworkInfo {
            interface: "en0".into(),
            received: 11_264,
            transmitted: 7_168,
        }];

        let speed = calculate_network_speed(None, &current, Duration::from_secs(15));

        assert_eq!(
            speed,
            NetworkSpeed {
                download: 0,
                upload: 0,
            }
        );
    }

    #[test]
    fn formats_speed_units_for_tray_labels() {
        assert_eq!(format_bytes_per_second(0), "0 B/s");
        assert_eq!(format_bytes_per_second(1_536), "1.5 KB/s");
        assert_eq!(format_bytes_per_second(1_572_864), "1.5 MB/s");
    }
}
