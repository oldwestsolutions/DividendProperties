use crate::permissions::SharingConfig;
use crate::workloads::{WorkloadEngine, WorkloadResourceUsage, WorkloadSpec};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceStatus {
    Online,
    Offline,
    Idle,
    Busy,
    Updating,
    Paused,
}

pub struct Scheduler {
    pub status: DeviceStatus,
}

impl Scheduler {
    pub fn new() -> Self {
        Self {
            status: DeviceStatus::Offline,
        }
    }

    pub fn compute_status(
        &self,
        authenticated: bool,
        participation_enabled: bool,
        paused: bool,
        engine: &WorkloadEngine,
        sharing: &SharingConfig,
    ) -> DeviceStatus {
        if !authenticated {
            return DeviceStatus::Offline;
        }
        if paused || !participation_enabled {
            return DeviceStatus::Paused;
        }
        if engine.active_workload().is_some() {
            return DeviceStatus::Busy;
        }
        if crate::permissions::is_sharing_allowed(sharing)
            && crate::permissions::within_allowed_hours(sharing)
        {
            DeviceStatus::Idle
        } else {
            DeviceStatus::Paused
        }
    }

    pub async fn execute_workload(
        spec: &WorkloadSpec,
        secret: &str,
    ) -> Result<WorkloadResourceUsage, String> {
        if !WorkloadEngine::verify_workload(spec, secret) {
            return Err("Workload signature verification failed".to_string());
        }

        // Simulated isolated execution — real workloads run in sandboxed environments.
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;

        Ok(WorkloadResourceUsage {
            cpu_percent_avg: 22.5,
            memory_bytes_peak: 256 * 1024 * 1024,
            duration_secs: 2,
        })
    }
}

impl Default for Scheduler {
    fn default() -> Self {
        Self::new()
    }
}
