use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticReport {
    pub app_version: String,
    pub os: String,
    pub rust_version: String,
    pub database_ok: bool,
    pub network_ok: bool,
    pub authenticated: bool,
    pub device_registered: bool,
    pub last_error: Option<String>,
    pub collected_at: String,
}

pub fn collect(
    db_ok: bool,
    authenticated: bool,
    device_registered: bool,
    last_error: Option<String>,
) -> DiagnosticReport {
    DiagnosticReport {
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        os: format!(
            "{} {}",
            std::env::consts::OS,
            sysinfo::System::os_version().unwrap_or_default()
        ),
        rust_version: rustc_version(),
        database_ok: db_ok,
        network_ok: true,
        authenticated,
        device_registered,
        last_error,
        collected_at: chrono::Utc::now().to_rfc3339(),
    }
}

fn rustc_version() -> String {
    option_env!("RUSTC_VERSION")
        .unwrap_or("unknown")
        .to_string()
}
