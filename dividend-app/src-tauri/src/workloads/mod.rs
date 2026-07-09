use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum WorkloadStatus {
    Pending,
    Verifying,
    Running,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkloadSpec {
    pub id: String,
    pub workload_type: String,
    pub resource_requirements: ResourceRequirements,
    pub payload_hash: String,
    pub signature: String,
    pub timeout_secs: u64,
    pub reward_usd: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceRequirements {
    pub cpu_percent: f32,
    pub memory_bytes: u64,
    pub gpu_required: bool,
    pub storage_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkloadRecord {
    pub id: String,
    pub workload_type: String,
    pub status: WorkloadStatus,
    pub resource_usage: Option<WorkloadResourceUsage>,
    pub reward_usd: f64,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkloadResourceUsage {
    pub cpu_percent_avg: f32,
    pub memory_bytes_peak: u64,
    pub duration_secs: u64,
}

pub struct WorkloadEngine {
    active: Option<WorkloadRecord>,
}

impl WorkloadEngine {
    pub fn new() -> Self {
        Self { active: None }
    }

    pub fn active_workload(&self) -> Option<&WorkloadRecord> {
        self.active.as_ref()
    }

    pub fn verify_workload(spec: &WorkloadSpec, secret: &str) -> bool {
        crypto::verify_workload_signature(&spec.id, &spec.payload_hash, &spec.signature, secret)
    }

    pub fn accept(&mut self, spec: WorkloadSpec) -> Result<WorkloadRecord, String> {
        if self.active.is_some() {
            return Err("A workload is already running".to_string());
        }

        let record = WorkloadRecord {
            id: spec.id.clone(),
            workload_type: spec.workload_type.clone(),
            status: WorkloadStatus::Pending,
            resource_usage: None,
            reward_usd: spec.reward_usd,
            started_at: None,
            completed_at: None,
            error: None,
        };
        self.active = Some(record.clone());
        Ok(record)
    }

    pub fn start(&mut self) -> Option<WorkloadRecord> {
        if let Some(ref mut w) = self.active {
            w.status = WorkloadStatus::Running;
            w.started_at = Some(chrono::Utc::now().to_rfc3339());
            return Some(w.clone());
        }
        None
    }

    pub fn complete(&mut self, usage: WorkloadResourceUsage) -> Option<WorkloadRecord> {
        if let Some(ref mut w) = self.active {
            w.status = WorkloadStatus::Completed;
            w.resource_usage = Some(usage);
            w.completed_at = Some(chrono::Utc::now().to_rfc3339());
            let done = w.clone();
            self.active = None;
            return Some(done);
        }
        None
    }

    pub fn fail(&mut self, error: String) -> Option<WorkloadRecord> {
        if let Some(ref mut w) = self.active {
            w.status = WorkloadStatus::Failed;
            w.error = Some(error);
            w.completed_at = Some(chrono::Utc::now().to_rfc3339());
            let done = w.clone();
            self.active = None;
            return Some(done);
        }
        None
    }

    pub fn cancel(&mut self) -> Option<WorkloadRecord> {
        if let Some(ref mut w) = self.active {
            w.status = WorkloadStatus::Cancelled;
            w.completed_at = Some(chrono::Utc::now().to_rfc3339());
            let done = w.clone();
            self.active = None;
            return Some(done);
        }
        None
    }

    pub fn simulate_incoming(secret: &str) -> WorkloadSpec {
        let id = format!("wld_{}", Uuid::new_v4().simple());
        let payload_hash = crypto::hash_payload("compute_benchmark_v1");
        let signature = crypto::sign_workload(&id, &payload_hash, secret);
        WorkloadSpec {
            id,
            workload_type: "compute_benchmark".to_string(),
            resource_requirements: ResourceRequirements {
                cpu_percent: 25.0,
                memory_bytes: 512 * 1024 * 1024,
                gpu_required: false,
                storage_bytes: 0,
            },
            payload_hash,
            signature,
            timeout_secs: 300,
            reward_usd: 0.15,
        }
    }
}

impl Default for WorkloadEngine {
    fn default() -> Self {
        Self::new()
    }
}

use crate::crypto;
