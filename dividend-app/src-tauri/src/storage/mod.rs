use crate::audit::AuditEvent;
use crate::workloads::WorkloadRecord;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceRecord {
    pub id: String,
    pub name: String,
    pub tags: Vec<String>,
    pub location_nickname: Option<String>,
    pub notes: Option<String>,
    pub registered_at: String,
    pub participation_enabled: bool,
    pub paused: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EarningsSummary {
    pub today_usd: f64,
    pub week_usd: f64,
    pub month_usd: f64,
    pub lifetime_usd: f64,
    pub pending_usd: f64,
    pub projected_monthly_usd: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub theme: String,
    pub notifications_enabled: bool,
    pub auto_start: bool,
    pub auto_update: bool,
    pub language: String,
    pub logging_level: String,
    pub crash_reporting: bool,
    pub onboarding_complete: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            notifications_enabled: true,
            auto_start: false,
            auto_update: true,
            language: "en".to_string(),
            logging_level: "info".to_string(),
            crash_reporting: false,
            onboarding_complete: false,
        }
    }
}

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn open() -> Result<Self, String> {
        let path = db_path()?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let conn = Connection::open(&path).map_err(|e| e.to_string())?;
        let db = Self { conn };
        db.migrate()?;
        Ok(db)
    }

    fn migrate(&self) -> Result<(), String> {
        self.conn
            .execute_batch(
                "
                CREATE TABLE IF NOT EXISTS settings (
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL
                );
                CREATE TABLE IF NOT EXISTS device (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    tags TEXT,
                    location_nickname TEXT,
                    notes TEXT,
                    registered_at TEXT NOT NULL,
                    participation_enabled INTEGER NOT NULL DEFAULT 1,
                    paused INTEGER NOT NULL DEFAULT 0
                );
                CREATE TABLE IF NOT EXISTS audit_events (
                    id TEXT PRIMARY KEY,
                    event_type TEXT NOT NULL,
                    details TEXT NOT NULL,
                    metadata TEXT,
                    timestamp TEXT NOT NULL
                );
                CREATE TABLE IF NOT EXISTS workloads (
                    id TEXT PRIMARY KEY,
                    workload_type TEXT NOT NULL,
                    status TEXT NOT NULL,
                    resource_usage TEXT,
                    reward_usd REAL NOT NULL,
                    started_at TEXT,
                    completed_at TEXT,
                    error TEXT
                );
                CREATE TABLE IF NOT EXISTS earnings (
                    id TEXT PRIMARY KEY,
                    amount_usd REAL NOT NULL,
                    status TEXT NOT NULL,
                    received_at TEXT NOT NULL,
                    workload_id TEXT
                );
                CREATE TABLE IF NOT EXISTS utilization_samples (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    cpu_percent REAL NOT NULL,
                    memory_used_bytes INTEGER NOT NULL,
                    memory_total_bytes INTEGER NOT NULL,
                    network_rx_bytes INTEGER NOT NULL,
                    network_tx_bytes INTEGER NOT NULL,
                    timestamp TEXT NOT NULL
                );
                CREATE INDEX IF NOT EXISTS idx_audit_timestamp ON audit_events(timestamp DESC);
                CREATE INDEX IF NOT EXISTS idx_workloads_completed ON workloads(completed_at DESC);
                ",
            )
            .map_err(|e| e.to_string())
    }

    pub fn get_settings(&self) -> Result<AppSettings, String> {
        let mut stmt = self
            .conn
            .prepare("SELECT value FROM settings WHERE key = 'app'")
            .map_err(|e| e.to_string())?;
        let result: Result<String, _> = stmt.query_row([], |row| row.get(0));
        match result {
            Ok(json) => serde_json::from_str(&json).map_err(|e| e.to_string()),
            Err(_) => Ok(AppSettings::default()),
        }
    }

    pub fn save_settings(&self, settings: &AppSettings) -> Result<(), String> {
        let json = serde_json::to_string(settings).map_err(|e| e.to_string())?;
        self.conn
            .execute(
                "INSERT OR REPLACE INTO settings (key, value) VALUES ('app', ?1)",
                params![json],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn get_device(&self) -> Result<Option<DeviceRecord>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, name, tags, location_nickname, notes, registered_at, participation_enabled, paused FROM device LIMIT 1",
            )
            .map_err(|e| e.to_string())?;
        let mut rows = stmt.query([]).map_err(|e| e.to_string())?;
        if let Some(row) = rows.next().map_err(|e| e.to_string())? {
            let tags_json: String = row.get(2).unwrap_or_else(|_| "[]".to_string());
            Ok(Some(DeviceRecord {
                id: row.get(0).map_err(|e| e.to_string())?,
                name: row.get(1).map_err(|e| e.to_string())?,
                tags: serde_json::from_str(&tags_json).unwrap_or_default(),
                location_nickname: row.get(3).map_err(|e| e.to_string())?,
                notes: row.get(4).map_err(|e| e.to_string())?,
                registered_at: row.get(5).map_err(|e| e.to_string())?,
                participation_enabled: row.get::<_, i32>(6).map_err(|e| e.to_string())? != 0,
                paused: row.get::<_, i32>(7).map_err(|e| e.to_string())? != 0,
            }))
        } else {
            Ok(None)
        }
    }

    pub fn save_device(&self, device: &DeviceRecord) -> Result<(), String> {
        let tags = serde_json::to_string(&device.tags).map_err(|e| e.to_string())?;
        self.conn
            .execute(
                "INSERT OR REPLACE INTO device (id, name, tags, location_nickname, notes, registered_at, participation_enabled, paused)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    device.id,
                    device.name,
                    tags,
                    device.location_nickname,
                    device.notes,
                    device.registered_at,
                    device.participation_enabled as i32,
                    device.paused as i32,
                ],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn remove_device(&self) -> Result<(), String> {
        self.conn
            .execute("DELETE FROM device", [])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn insert_audit_event(&self, event: &AuditEvent) -> Result<(), String> {
        let metadata = event
            .metadata
            .as_ref()
            .map(|m| serde_json::to_string(m).unwrap_or_default());
        self.conn
            .execute(
                "INSERT INTO audit_events (id, event_type, details, metadata, timestamp) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    event.id,
                    serde_json::to_string(&event.event_type).map_err(|e| e.to_string())?,
                    event.details,
                    metadata,
                    event.timestamp,
                ],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn list_audit_events(&self, limit: u32) -> Result<Vec<AuditEvent>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, event_type, details, metadata, timestamp FROM audit_events ORDER BY timestamp DESC LIMIT ?1",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![limit], |row| {
                let event_type_str: String = row.get(1)?;
                let metadata_str: Option<String> = row.get(3)?;
                Ok(AuditEvent {
                    id: row.get(0)?,
                    event_type: serde_json::from_str(&event_type_str).unwrap_or(
                        crate::audit::AuditEventType::Error,
                    ),
                    details: row.get(2)?,
                    metadata: metadata_str
                        .and_then(|s| serde_json::from_str(&s).ok()),
                    timestamp: row.get(4)?,
                })
            })
            .map_err(|e| e.to_string())?;

        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())
    }

    pub fn save_workload(&self, workload: &WorkloadRecord) -> Result<(), String> {
        let usage = workload
            .resource_usage
            .as_ref()
            .map(|u| serde_json::to_string(u).unwrap_or_default());
        self.conn
            .execute(
                "INSERT OR REPLACE INTO workloads (id, workload_type, status, resource_usage, reward_usd, started_at, completed_at, error)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    workload.id,
                    workload.workload_type,
                    serde_json::to_string(&workload.status).map_err(|e| e.to_string())?,
                    usage,
                    workload.reward_usd,
                    workload.started_at,
                    workload.completed_at,
                    workload.error,
                ],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn list_workloads(&self, limit: u32) -> Result<Vec<WorkloadRecord>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, workload_type, status, resource_usage, reward_usd, started_at, completed_at, error
                 FROM workloads ORDER BY COALESCE(completed_at, started_at) DESC LIMIT ?1",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![limit], |row| {
                let status_str: String = row.get(2)?;
                let usage_str: Option<String> = row.get(3)?;
                Ok(WorkloadRecord {
                    id: row.get(0)?,
                    workload_type: row.get(1)?,
                    status: serde_json::from_str(&status_str)
                        .unwrap_or(crate::workloads::WorkloadStatus::Failed),
                    resource_usage: usage_str.and_then(|s| serde_json::from_str(&s).ok()),
                    reward_usd: row.get(4)?,
                    started_at: row.get(5)?,
                    completed_at: row.get(6)?,
                    error: row.get(7)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())
    }

    pub fn record_earning(
        &self,
        id: &str,
        amount_usd: f64,
        status: &str,
        workload_id: Option<&str>,
    ) -> Result<(), String> {
        self.conn
            .execute(
                "INSERT INTO earnings (id, amount_usd, status, received_at, workload_id) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    id,
                    amount_usd,
                    status,
                    chrono::Utc::now().to_rfc3339(),
                    workload_id
                ],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn get_earnings_summary(&self) -> Result<EarningsSummary, String> {
        let now = chrono::Utc::now();
        let today_start = now.date_naive().and_hms_opt(0, 0, 0).unwrap();
        let week_start = now - chrono::Duration::days(7);
        let month_start = now - chrono::Duration::days(30);

        let lifetime: f64 = self.conn
            .query_row(
                "SELECT COALESCE(SUM(amount_usd), 0) FROM earnings WHERE status = 'completed'",
                [],
                |row| row.get(0),
            )
            .unwrap_or(0.0);

        let today: f64 = self.conn
            .query_row(
                "SELECT COALESCE(SUM(amount_usd), 0) FROM earnings WHERE status = 'completed' AND received_at >= ?1",
                params![today_start.format("%Y-%m-%dT%H:%M:%S").to_string()],
                |row| row.get(0),
            )
            .unwrap_or(0.0);

        let week: f64 = self.conn
            .query_row(
                "SELECT COALESCE(SUM(amount_usd), 0) FROM earnings WHERE status = 'completed' AND received_at >= ?1",
                params![week_start.to_rfc3339()],
                |row| row.get(0),
            )
            .unwrap_or(0.0);

        let month: f64 = self.conn
            .query_row(
                "SELECT COALESCE(SUM(amount_usd), 0) FROM earnings WHERE status = 'completed' AND received_at >= ?1",
                params![month_start.to_rfc3339()],
                |row| row.get(0),
            )
            .unwrap_or(0.0);

        let pending: f64 = self.conn
            .query_row(
                "SELECT COALESCE(SUM(amount_usd), 0) FROM earnings WHERE status = 'pending'",
                [],
                |row| row.get(0),
            )
            .unwrap_or(0.0);

        Ok(EarningsSummary {
            today_usd: today,
            week_usd: week,
            month_usd: month,
            lifetime_usd: lifetime,
            pending_usd: pending,
            projected_monthly_usd: if week > 0.0 { week / 7.0 * 30.0 } else { 0.0 },
        })
    }

    pub fn save_utilization_sample(
        &self,
        cpu_percent: f32,
        memory_used: u64,
        memory_total: u64,
        rx: u64,
        tx: u64,
        timestamp: &str,
    ) -> Result<(), String> {
        self.conn
            .execute(
                "INSERT INTO utilization_samples (cpu_percent, memory_used_bytes, memory_total_bytes, network_rx_bytes, network_tx_bytes, timestamp)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![cpu_percent, memory_used, memory_total, rx, tx, timestamp],
            )
            .map_err(|e| e.to_string())?;
        self.conn
            .execute(
                "DELETE FROM utilization_samples WHERE id NOT IN (
                    SELECT id FROM utilization_samples ORDER BY timestamp DESC LIMIT 3600
                )",
                [],
            )
            .ok();
        Ok(())
    }

    pub fn get_utilization_history(&self, limit: u32) -> Result<Vec<serde_json::Value>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT cpu_percent, memory_used_bytes, memory_total_bytes, network_rx_bytes, network_tx_bytes, timestamp
                 FROM utilization_samples ORDER BY timestamp DESC LIMIT ?1",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![limit], |row| {
                Ok(serde_json::json!({
                    "cpu_percent": row.get::<_, f32>(0)?,
                    "memory_used_bytes": row.get::<_, i64>(1)?,
                    "memory_total_bytes": row.get::<_, i64>(2)?,
                    "network_rx_bytes": row.get::<_, i64>(3)?,
                    "network_tx_bytes": row.get::<_, i64>(4)?,
                    "timestamp": row.get::<_, String>(5)?,
                }))
            })
            .map_err(|e| e.to_string())?;
        let mut results: Vec<_> = rows
            .filter_map(|r| r.ok())
            .collect();
        results.reverse();
        Ok(results)
    }

    pub fn export_data(&self) -> Result<String, String> {
        let settings = self.get_settings()?;
        let device = self.get_device()?;
        let audit = self.list_audit_events(1000)?;
        let workloads = self.list_workloads(1000)?;
        let earnings = self.get_earnings_summary()?;
        serde_json::to_string_pretty(&serde_json::json!({
            "exported_at": chrono::Utc::now().to_rfc3339(),
            "settings": settings,
            "device": device,
            "audit_events": audit,
            "workloads": workloads,
            "earnings": earnings,
        }))
        .map_err(|e| e.to_string())
    }
}

fn db_path() -> Result<PathBuf, String> {
    let base = dirs::data_dir().ok_or("Could not resolve data directory")?;
    Ok(base.join("dividend-properties").join("app.db"))
}
