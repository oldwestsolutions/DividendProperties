use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuInfo {
    pub model: String,
    pub architecture: String,
    pub cores: u32,
    pub threads: u32,
    pub frequency_mhz: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryInfo {
    pub total_bytes: u64,
    pub available_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuInfo {
    pub vendor: String,
    pub model: String,
    pub vram_bytes: Option<u64>,
    pub compute_capable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageInfo {
    pub name: String,
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub drive_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkInterface {
    pub name: String,
    pub mac_address: Option<String>,
    pub ipv4: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkInfo {
    pub interfaces: Vec<NetworkInterface>,
    pub download_mbps: Option<f64>,
    pub upload_mbps: Option<f64>,
    pub latency_ms: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OsInfo {
    pub name: String,
    pub version: String,
    pub architecture: String,
    pub hostname: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareProfile {
    pub cpu: CpuInfo,
    pub memory: MemoryInfo,
    pub gpus: Vec<GpuInfo>,
    pub storage: Vec<StorageInfo>,
    pub network: NetworkInfo,
    pub os: OsInfo,
    pub benchmark_score: Option<u32>,
    pub detected_at: String,
}

pub fn detect() -> HardwareProfile {
    let mut sys = sysinfo::System::new_all();
    sys.refresh_all();

    let cpu = detect_cpu(&sys);
    let memory = detect_memory(&sys);
    let gpus = detect_gpus();
    let storage = detect_storage();
    let network = detect_network();
    let os = detect_os(&sys);

    HardwareProfile {
        cpu,
        memory,
        gpus,
        storage,
        network,
        os,
        benchmark_score: None,
        detected_at: chrono::Utc::now().to_rfc3339(),
    }
}

pub fn run_benchmark() -> u32 {
    let start = std::time::Instant::now();
    let mut acc: u64 = 0;
    for i in 0..5_000_000u64 {
        acc = acc.wrapping_add(i.wrapping_mul(17));
    }
    let elapsed = start.elapsed().as_micros().max(1) as u32;
    let score = (5_000_000u32).saturating_mul(1000) / elapsed;
    let _ = acc;
    score.clamp(100, 100_000)
}

fn detect_cpu(sys: &sysinfo::System) -> CpuInfo {
    let cpus = sys.cpus();
    let first = cpus.first();
    CpuInfo {
        model: first
            .map(|c| c.brand().to_string())
            .unwrap_or_else(|| "Unknown CPU".to_string()),
        architecture: std::env::consts::ARCH.to_string(),
        cores: sys.physical_core_count().unwrap_or(cpus.len()) as u32,
        threads: cpus.len() as u32,
        frequency_mhz: first.map(|c| c.frequency()).unwrap_or(0),
    }
}

fn detect_memory(sys: &sysinfo::System) -> MemoryInfo {
    MemoryInfo {
        total_bytes: sys.total_memory(),
        available_bytes: sys.available_memory(),
    }
}

fn detect_gpus() -> Vec<GpuInfo> {
    // Platform-specific GPU detection is limited without vendor SDKs.
    // Provide a sensible placeholder that can be extended per-platform.
    vec![GpuInfo {
        vendor: "Unknown".to_string(),
        model: "Integrated / Undetected GPU".to_string(),
        vram_bytes: None,
        compute_capable: false,
    }]
}

fn detect_storage() -> Vec<StorageInfo> {
    let mut disks = sysinfo::Disks::new_with_refreshed_list();
    disks.refresh(false);

    disks
        .iter()
        .map(|disk| {
            let kind = match disk.kind() {
                sysinfo::DiskKind::SSD => "ssd",
                sysinfo::DiskKind::HDD => "hdd",
                _ => "unknown",
            };
            StorageInfo {
                name: disk.name().to_string_lossy().to_string(),
                total_bytes: disk.total_space(),
                available_bytes: disk.available_space(),
                drive_type: kind.to_string(),
            }
        })
        .collect()
}

fn detect_network() -> NetworkInfo {
    let networks = sysinfo::Networks::new_with_refreshed_list();
    let interfaces: Vec<NetworkInterface> = networks
        .iter()
        .map(|(name, _)| NetworkInterface {
            name: name.clone(),
            mac_address: None,
            ipv4: None,
        })
        .collect();

    NetworkInfo {
        interfaces,
        download_mbps: None,
        upload_mbps: None,
        latency_ms: None,
    }
}

fn detect_os(_sys: &sysinfo::System) -> OsInfo {
    OsInfo {
        name: sysinfo::System::name().unwrap_or_else(|| std::env::consts::OS.to_string()),
        version: sysinfo::System::os_version().unwrap_or_default(),
        architecture: std::env::consts::ARCH.to_string(),
        hostname: sysinfo::System::host_name().unwrap_or_else(|| "localhost".to_string()),
    }
}
