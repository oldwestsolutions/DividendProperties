use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditEventType {
    DeviceRegistered,
    SettingsChanged,
    WorkloadReceived,
    WorkloadStarted,
    WorkloadCompleted,
    WorkloadFailed,
    DividendReceived,
    UpdateInstalled,
    AuthLogin,
    AuthLogout,
    ParticipationPaused,
    ParticipationResumed,
    DeviceRemoved,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEvent {
    pub id: String,
    pub event_type: AuditEventType,
    pub details: String,
    pub metadata: Option<serde_json::Value>,
    pub timestamp: String,
}

pub struct AuditLogger;

impl AuditLogger {
    pub fn log(
        storage: &crate::storage::Database,
        event_type: AuditEventType,
        details: impl Into<String>,
        metadata: Option<serde_json::Value>,
    ) -> Result<AuditEvent, String> {
        let event = AuditEvent {
            id: format!("aud_{}", Uuid::new_v4().simple()),
            event_type,
            details: details.into(),
            metadata,
            timestamp: chrono::Utc::now().to_rfc3339(),
        };
        storage.insert_audit_event(&event)?;
        Ok(event)
    }
}
