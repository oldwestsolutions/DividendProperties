mod audit;
mod auth;
mod crypto;
mod diagnostics;
mod hardware;
mod monitoring;
mod networking;
mod permissions;
mod scheduler;
mod storage;
mod updater;
mod workloads;

use audit::{AuditEvent, AuditEventType, AuditLogger};
use hardware::HardwareProfile;
use monitoring::{Monitor, ResourceUtilization};
use networking::{ApiClient, AuthSession, DeviceRegistration};
use parking_lot::Mutex;
use permissions::SharingConfig;
use scheduler::Scheduler;
use storage::{AppSettings, DeviceRecord, EarningsSummary};
use workloads::{WorkloadEngine, WorkloadRecord};
use tauri::{AppHandle, Emitter, State};

pub struct AppState {
    pub db: Mutex<storage::Database>,
    pub api: Mutex<ApiClient>,
    pub monitor: Mutex<Monitor>,
    pub workload_engine: Mutex<WorkloadEngine>,
    pub scheduler: Mutex<Scheduler>,
    pub sharing_config: Mutex<SharingConfig>,
    pub hardware_profile: Mutex<Option<HardwareProfile>>,
    pub device_key: Mutex<[u8; 32]>,
    pub last_error: Mutex<Option<String>>,
}

impl AppState {
    pub fn new() -> Result<Self, String> {
        Ok(Self {
            db: Mutex::new(storage::Database::open()?),
            api: Mutex::new(ApiClient::new()),
            monitor: Mutex::new(Monitor::new()),
            workload_engine: Mutex::new(WorkloadEngine::new()),
            scheduler: Mutex::new(Scheduler::new()),
            sharing_config: Mutex::new(SharingConfig::default()),
            hardware_profile: Mutex::new(None),
            device_key: Mutex::new(crypto::generate_device_key()),
            last_error: Mutex::new(None),
        })
    }
}

#[tauri::command]
fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    state.db.lock().get_settings()
}

#[tauri::command]
fn save_settings(state: State<'_, AppState>, settings: AppSettings) -> Result<(), String> {
    let db = state.db.lock();
    db.save_settings(&settings)?;
    AuditLogger::log(
        &db,
        AuditEventType::SettingsChanged,
        "Application settings updated",
        None,
    )?;
    Ok(())
}

#[tauri::command]
fn login(
    state: State<'_, AppState>,
    email: String,
    password: String,
) -> Result<AuthSession, String> {
    if !auth::validate_email(&email) {
        return Err("Invalid email address".to_string());
    }
    if !auth::validate_password(&password) {
        return Err("Password must be at least 8 characters".to_string());
    }

    let session = state.api.lock().login(&email, &password)?;
    let db = state.db.lock();
    AuditLogger::log(
        &db,
        AuditEventType::AuthLogin,
        format!("User signed in: {email}"),
        None,
    )?;
    Ok(session)
}

#[tauri::command]
fn register(
    state: State<'_, AppState>,
    email: String,
    password: String,
    name: String,
) -> Result<AuthSession, String> {
    if !auth::validate_email(&email) {
        return Err("Invalid email address".to_string());
    }
    if !auth::validate_password(&password) {
        return Err("Password must be at least 8 characters".to_string());
    }

    state.api.lock().register(&email, &password, &name)
}

#[tauri::command]
fn logout(state: State<'_, AppState>) -> Result<(), String> {
    state.api.lock().clear_session();
    let db = state.db.lock();
    AuditLogger::log(&db, AuditEventType::AuthLogout, "User signed out", None)?;
    Ok(())
}

#[tauri::command]
fn get_session(state: State<'_, AppState>) -> Option<AuthSession> {
    state.api.lock().session().cloned()
}

#[tauri::command]
fn detect_hardware(state: State<'_, AppState>) -> Result<HardwareProfile, String> {
    let profile = hardware::detect();
    *state.hardware_profile.lock() = Some(profile.clone());
    Ok(profile)
}

#[tauri::command]
fn run_benchmark(state: State<'_, AppState>) -> Result<u32, String> {
    let score = hardware::run_benchmark();
    if let Some(ref mut profile) = *state.hardware_profile.lock() {
        profile.benchmark_score = Some(score);
    }
    Ok(score)
}

#[tauri::command]
fn get_hardware_profile(state: State<'_, AppState>) -> Option<HardwareProfile> {
    state.hardware_profile.lock().clone()
}

#[tauri::command]
fn get_sharing_config(state: State<'_, AppState>) -> SharingConfig {
    state.sharing_config.lock().clone()
}

#[tauri::command]
fn set_sharing_config(state: State<'_, AppState>, config: SharingConfig) -> Result<(), String> {
    *state.sharing_config.lock() = config;
    let db = state.db.lock();
    AuditLogger::log(
        &db,
        AuditEventType::SettingsChanged,
        "Resource sharing configuration updated",
        None,
    )?;
    Ok(())
}

#[tauri::command]
fn register_device(
    state: State<'_, AppState>,
    name: String,
    app: AppHandle,
) -> Result<DeviceRecord, String> {
    let profile = state
        .hardware_profile
        .lock()
        .clone()
        .ok_or("Hardware profile not detected. Run hardware detection first.")?;

    let sharing = state.sharing_config.lock().clone();
    let device_id = format!("dev_{}", uuid::Uuid::new_v4().simple());

    let device = DeviceRecord {
        id: device_id.clone(),
        name: name.clone(),
        tags: vec![],
        location_nickname: None,
        notes: None,
        registered_at: chrono::Utc::now().to_rfc3339(),
        participation_enabled: true,
        paused: false,
    };

    let registration = DeviceRegistration {
        device_id: device_id.clone(),
        name: name.clone(),
        hardware_profile: profile,
        sharing_config: sharing,
    };

    state.api.lock().register_device(&registration)?;

    let db = state.db.lock();
    db.save_device(&device)?;
    AuditLogger::log(
        &db,
        AuditEventType::DeviceRegistered,
        format!("Device registered: {name}"),
        Some(serde_json::json!({ "device_id": device_id })),
    )?;

    let mut settings = db.get_settings()?;
    settings.onboarding_complete = true;
    db.save_settings(&settings)?;

    app.emit("device-registered", &device).ok();
    Ok(device)
}

#[tauri::command]
fn get_device(state: State<'_, AppState>) -> Result<Option<DeviceRecord>, String> {
    state.db.lock().get_device()
}

#[tauri::command]
fn update_device(state: State<'_, AppState>, device: DeviceRecord) -> Result<DeviceRecord, String> {
    state.db.lock().save_device(&device)?;
    Ok(device)
}

#[tauri::command]
fn pause_participation(state: State<'_, AppState>) -> Result<DeviceRecord, String> {
    let db = state.db.lock();
    let mut device = db.get_device()?.ok_or("No device registered")?;
    device.paused = true;
    db.save_device(&device)?;
    AuditLogger::log(
        &db,
        AuditEventType::ParticipationPaused,
        "Device participation paused",
        None,
    )?;
    Ok(device)
}

#[tauri::command]
fn resume_participation(state: State<'_, AppState>) -> Result<DeviceRecord, String> {
    let db = state.db.lock();
    let mut device = db.get_device()?.ok_or("No device registered")?;
    device.paused = false;
    db.save_device(&device)?;
    AuditLogger::log(
        &db,
        AuditEventType::ParticipationResumed,
        "Device participation resumed",
        None,
    )?;
    Ok(device)
}

#[tauri::command]
fn remove_device(state: State<'_, AppState>) -> Result<(), String> {
    let db = state.db.lock();
    db.remove_device()?;
    AuditLogger::log(
        &db,
        AuditEventType::DeviceRemoved,
        "Device removed from network",
        None,
    )?;
    Ok(())
}

#[tauri::command]
fn get_device_status(state: State<'_, AppState>) -> String {
    let authenticated = state.api.lock().session().is_some();
    let device = state.db.lock().get_device().ok().flatten();
    let participation_enabled = device.as_ref().map(|d| d.participation_enabled).unwrap_or(false);
    let paused = device.as_ref().map(|d| d.paused).unwrap_or(false);
    let engine = state.workload_engine.lock();
    let sharing = state.sharing_config.lock();

    let status = state.scheduler.lock().compute_status(
        authenticated,
        participation_enabled,
        paused,
        &engine,
        &sharing,
    );
    serde_json::to_value(&status)
        .ok()
        .and_then(|v| v.as_str().map(|s| s.to_string()))
        .unwrap_or_else(|| "offline".to_string())
}

#[tauri::command]
fn get_utilization(state: State<'_, AppState>) -> ResourceUtilization {
    let util = state.monitor.lock().sample();
    state
        .db
        .lock()
        .save_utilization_sample(
            util.cpu_percent,
            util.memory_used_bytes,
            util.memory_total_bytes,
            util.network_rx_bytes,
            util.network_tx_bytes,
            &util.timestamp,
        )
        .ok();
    util
}

#[tauri::command]
fn get_utilization_history(state: State<'_, AppState>, limit: u32) -> Result<Vec<serde_json::Value>, String> {
    state.db.lock().get_utilization_history(limit)
}

#[tauri::command]
fn get_earnings(state: State<'_, AppState>) -> Result<EarningsSummary, String> {
    state.db.lock().get_earnings_summary()
}

#[tauri::command]
fn list_workloads(state: State<'_, AppState>, limit: u32) -> Result<Vec<WorkloadRecord>, String> {
    state.db.lock().list_workloads(limit)
}

#[tauri::command]
fn list_audit_events(state: State<'_, AppState>, limit: u32) -> Result<Vec<AuditEvent>, String> {
    state.db.lock().list_audit_events(limit)
}

#[tauri::command]
async fn simulate_workload(state: State<'_, AppState>, app: AppHandle) -> Result<WorkloadRecord, String> {
    let secret = hex::encode(*state.device_key.lock());
    let spec = WorkloadEngine::simulate_incoming(&secret);

    {
        let db = state.db.lock();
        AuditLogger::log(
            &db,
            AuditEventType::WorkloadReceived,
            format!("Workload received: {}", spec.id),
            Some(serde_json::json!({ "type": spec.workload_type })),
        )?;
    }

    let workload_id = spec.id.clone();
    {
        let mut engine = state.workload_engine.lock();
        engine.accept(spec.clone())?;
        engine.start();
        let db = state.db.lock();
        AuditLogger::log(
            &db,
            AuditEventType::WorkloadStarted,
            format!("Workload started: {workload_id}"),
            None,
        )?;
        app.emit("workload-started", &workload_id).ok();
    }

    let usage = scheduler::Scheduler::execute_workload(&spec, &secret).await?;

    let completed = {
        let mut engine = state.workload_engine.lock();
        engine
            .complete(usage)
            .ok_or("Failed to complete workload")?
    };

    {
        let db = state.db.lock();
        db.save_workload(&completed)?;
        AuditLogger::log(
            &db,
            AuditEventType::WorkloadCompleted,
            format!("Workload completed: {}", completed.id),
            Some(serde_json::json!({ "reward_usd": completed.reward_usd })),
        )?;

        let earning_id = format!("ern_{}", uuid::Uuid::new_v4().simple());
        db.record_earning(&earning_id, completed.reward_usd, "completed", Some(&completed.id))?;
        AuditLogger::log(
            &db,
            AuditEventType::DividendReceived,
            format!("Dividend received: ${:.2}", completed.reward_usd),
            Some(serde_json::json!({ "amount_usd": completed.reward_usd })),
        )?;
    }

    app.emit("dividend-received", serde_json::json!({
        "amount_usd": completed.reward_usd,
        "workload_id": completed.id,
    }))
    .ok();

    Ok(completed)
}

#[tauri::command]
fn get_diagnostics(state: State<'_, AppState>) -> diagnostics::DiagnosticReport {
    let db_ok = state.db.lock().get_settings().is_ok();
    let authenticated = state.api.lock().session().is_some();
    let device_registered = state
        .db
        .lock()
        .get_device()
        .ok()
        .flatten()
        .is_some();
    let last_error = state.last_error.lock().clone();
    diagnostics::collect(db_ok, authenticated, device_registered, last_error)
}

#[tauri::command]
fn check_updates() -> updater::UpdateInfo {
    updater::check_for_updates()
}

#[tauri::command]
fn export_data(state: State<'_, AppState>) -> Result<String, String> {
    state.db.lock().export_data()
}

#[tauri::command]
fn complete_onboarding(state: State<'_, AppState>) -> Result<(), String> {
    let db = state.db.lock();
    let mut settings = db.get_settings()?;
    settings.onboarding_complete = true;
    db.save_settings(&settings)?;
    Ok(())
}

pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .init();

    let state = AppState::new().expect("Failed to initialize application state");

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![]),
        ))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_store::Builder::new().build())
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            get_settings,
            save_settings,
            login,
            register,
            logout,
            get_session,
            detect_hardware,
            run_benchmark,
            get_hardware_profile,
            get_sharing_config,
            set_sharing_config,
            register_device,
            get_device,
            update_device,
            pause_participation,
            resume_participation,
            remove_device,
            get_device_status,
            get_utilization,
            get_utilization_history,
            get_earnings,
            list_workloads,
            list_audit_events,
            simulate_workload,
            get_diagnostics,
            check_updates,
            export_data,
            complete_onboarding,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
