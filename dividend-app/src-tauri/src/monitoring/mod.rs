use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceUtilization {
    pub cpu_percent: f32,
    pub memory_used_bytes: u64,
    pub memory_total_bytes: u64,
    pub storage_used_bytes: u64,
    pub storage_total_bytes: u64,
    pub network_rx_bytes: u64,
    pub network_tx_bytes: u64,
    pub gpu_percent: Option<f32>,
    pub temperature_celsius: Option<f32>,
    pub timestamp: String,
}

pub struct Monitor {
    system: sysinfo::System,
    networks: sysinfo::Networks,
    last_rx: u64,
    last_tx: u64,
}

impl Monitor {
    pub fn new() -> Self {
        Self {
            system: sysinfo::System::new_all(),
            networks: sysinfo::Networks::new_with_refreshed_list(),
            last_rx: 0,
            last_tx: 0,
        }
    }

    pub fn sample(&mut self) -> ResourceUtilization {
        self.system.refresh_cpu_usage();
        self.system.refresh_memory();
        self.networks.refresh(false);

        let (rx, tx) = self.networks.iter().fold((0u64, 0u64), |(rx, tx), (_, data)| {
            (rx + data.total_received(), tx + data.total_transmitted())
        });

        let cpu_percent = self.system.global_cpu_usage();
        let memory_used = self.system.used_memory();
        let memory_total = self.system.total_memory();

        let mut disks = sysinfo::Disks::new_with_refreshed_list();
        disks.refresh(false);
        let (storage_used, storage_total) = disks.iter().fold((0u64, 0u64), |(u, t), d| {
            (u + d.total_space().saturating_sub(d.available_space()), t + d.total_space())
        });

        let util = ResourceUtilization {
            cpu_percent,
            memory_used_bytes: memory_used,
            memory_total_bytes: memory_total,
            storage_used_bytes: storage_used,
            storage_total_bytes: storage_total,
            network_rx_bytes: rx.saturating_sub(self.last_rx),
            network_tx_bytes: tx.saturating_sub(self.last_tx),
            gpu_percent: None,
            temperature_celsius: None,
            timestamp: chrono::Utc::now().to_rfc3339(),
        };

        self.last_rx = rx;
        self.last_tx = tx;
        util
    }
}

impl Default for Monitor {
    fn default() -> Self {
        Self::new()
    }
}
