use serde::Serialize;
use std::thread;
use std::time::Duration;
use sysinfo::{
    CpuRefreshKind, Disks, RefreshKind, System,
    MemoryRefreshKind,
};

#[derive(Serialize, Clone)]
pub struct OsInfo {
    pub name: Option<String>,
    pub kernel_version: Option<String>,
    pub os_version: Option<String>,
    pub host_name: Option<String>,
}

#[derive(Serialize, Clone)]
pub struct CpuInfo {
    pub cores: usize,
    pub usage_percent: f32,
    pub per_core_percent: Vec<f32>,
}

#[derive(Serialize, Clone)]
pub struct MemoryInfo {
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub used_percent: f32,
}

#[derive(Serialize, Clone)]
pub struct DiskInfo {
    pub name: String,
    pub fs: String,
    pub mount: String,
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub used_percent: f32,
}

#[derive(Serialize, Clone)]
pub struct Snapshot {
    pub timestamp_ms: i64,
    pub os: OsInfo,
    pub cpu: CpuInfo,
    pub memory: MemoryInfo,
    pub disks: Vec<DiskInfo>,
}

fn calc_percent(numer: u128, denom: u128) -> f32 {
    if denom == 0 { 0.0 } else { (numer as f64 / denom as f64 * 100.0) as f32 }
}

pub fn collect_snapshot(_tick_sleep_ms: u64) -> Snapshot {
    // Prepare a System with specific refresh kinds to keep this efficient.
    let mut sys = System::new_with_specifics(
        RefreshKind::nothing()
            .with_cpu(CpuRefreshKind::everything())
            .with_memory(MemoryRefreshKind::everything())
    );

    // CPU usage needs two refreshes with at least MINIMUM_CPU_UPDATE_INTERVAL sleep.
    // Sleep at least the sysinfo minimum; if tick_sleep_ms is smaller, still sleep the minimum.
    let min = sysinfo::MINIMUM_CPU_UPDATE_INTERVAL;
    thread::sleep(min);
    sys.refresh_cpu_all();
    // Also refresh memory after the second pass to align with the CPU reading.
    sys.refresh_memory();

    // CPU
    let cores = sys.cpus().len();
    let per_core: Vec<f32> = sys.cpus().iter().map(|c| c.cpu_usage()).collect();
    println!("cores:{}, per_core:{:?}", cores, per_core);
    // Global CPU usage: average of per-core (sysinfo also has global_cpu_usage in newer series; here we compute mean)
    let usage_percent = if cores > 0 {
        per_core.iter().copied().sum::<f32>() / cores as f32
    } else {
        0.0
    };

    // Memory (bytes in 0.34.x)
    let total = sys.total_memory();
    let used = sys.used_memory();
    let mem_pct = calc_percent(used as u128, total as u128);

    // OS info (static getters)
    let os = OsInfo {
        name: System::name(),
        kernel_version: System::kernel_version(),
        os_version: System::os_version(),
        host_name: System::host_name(),
    };

    // Disks
    let disks = Disks::new_with_refreshed_list();
    let mut disk_infos = Vec::new();
    for d in disks.list() {
        let total = d.total_space();
        let avail = d.available_space();
        let used_pct = calc_percent((total as u128).saturating_sub(avail as u128), total as u128);
        let name = d.name().to_string_lossy().to_string();
        let fs = d.file_system().to_string_lossy().to_string();
        let mount = d.mount_point().to_string_lossy().to_string();
        disk_infos.push(DiskInfo {
            name,
            fs,
            mount,
            total_bytes: total,
            available_bytes: avail,
            used_percent: used_pct,
        });
    }

    Snapshot {
        timestamp_ms: chrono::Utc::now().timestamp_millis(),
        os,
        cpu: CpuInfo {
            cores,
            usage_percent,
            per_core_percent: per_core,
        },
        memory: MemoryInfo {
            total_bytes: total,
            used_bytes: used,
            used_percent: mem_pct,
        },
        disks: disk_infos,
    }
}
