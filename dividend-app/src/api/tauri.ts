import { invoke } from "@tauri-apps/api/core";

export interface AppSettings {
  theme: string;
  notifications_enabled: boolean;
  auto_start: boolean;
  auto_update: boolean;
  language: string;
  logging_level: string;
  crash_reporting: boolean;
  onboarding_complete: boolean;
}

export interface AuthSession {
  access_token: string;
  refresh_token?: string;
  user_id: string;
  email: string;
  expires_at?: string;
}

export interface CpuInfo {
  model: string;
  architecture: string;
  cores: number;
  threads: number;
  frequency_mhz: number;
}

export interface MemoryInfo {
  total_bytes: number;
  available_bytes: number;
}

export interface GpuInfo {
  vendor: string;
  model: string;
  vram_bytes?: number;
  compute_capable: boolean;
}

export interface StorageInfo {
  name: string;
  total_bytes: number;
  available_bytes: number;
  drive_type: string;
}

export interface HardwareProfile {
  cpu: CpuInfo;
  memory: MemoryInfo;
  gpus: GpuInfo[];
  storage: StorageInfo[];
  network: {
    interfaces: { name: string; mac_address?: string; ipv4?: string }[];
    download_mbps?: number;
    upload_mbps?: number;
    latency_ms?: number;
  };
  os: { name: string; version: string; architecture: string; hostname: string };
  benchmark_score?: number;
  detected_at: string;
}

export interface ResourceLimits {
  max_cpu_percent: number;
  max_ram_bytes: number;
  max_storage_bytes: number;
  max_bandwidth_mbps: number;
  allowed_hours_start?: number;
  allowed_hours_end?: number;
  battery_only: boolean;
  idle_only: boolean;
  max_temperature_celsius?: number;
}

export interface SharingConfig {
  share_cpu: boolean;
  share_gpu: boolean;
  share_ram: boolean;
  share_storage: boolean;
  share_network: boolean;
  limits: ResourceLimits;
}

export interface DeviceRecord {
  id: string;
  name: string;
  tags: string[];
  location_nickname?: string;
  notes?: string;
  registered_at: string;
  participation_enabled: boolean;
  paused: boolean;
}

export interface ResourceUtilization {
  cpu_percent: number;
  memory_used_bytes: number;
  memory_total_bytes: number;
  storage_used_bytes: number;
  storage_total_bytes: number;
  network_rx_bytes: number;
  network_tx_bytes: number;
  gpu_percent?: number;
  temperature_celsius?: number;
  timestamp: string;
}

export interface EarningsSummary {
  today_usd: number;
  week_usd: number;
  month_usd: number;
  lifetime_usd: number;
  pending_usd: number;
  projected_monthly_usd: number;
}

export interface WorkloadRecord {
  id: string;
  workload_type: string;
  status: string;
  resource_usage?: {
    cpu_percent_avg: number;
    memory_bytes_peak: number;
    duration_secs: number;
  };
  reward_usd: number;
  started_at?: string;
  completed_at?: string;
  error?: string;
}

export interface AuditEvent {
  id: string;
  event_type: string;
  details: string;
  metadata?: Record<string, unknown>;
  timestamp: string;
}

export type DeviceStatus =
  | "online"
  | "offline"
  | "idle"
  | "busy"
  | "updating"
  | "paused";

export const api = {
  getSettings: () => invoke<AppSettings>("get_settings"),
  saveSettings: (settings: AppSettings) => invoke<void>("save_settings", { settings }),
  login: (email: string, password: string) =>
    invoke<AuthSession>("login", { email, password }),
  register: (email: string, password: string, name: string) =>
    invoke<AuthSession>("register", { email, password, name }),
  logout: () => invoke<void>("logout"),
  getSession: () => invoke<AuthSession | null>("get_session"),
  detectHardware: () => invoke<HardwareProfile>("detect_hardware"),
  runBenchmark: () => invoke<number>("run_benchmark"),
  getHardwareProfile: () => invoke<HardwareProfile | null>("get_hardware_profile"),
  getSharingConfig: () => invoke<SharingConfig>("get_sharing_config"),
  setSharingConfig: (config: SharingConfig) =>
    invoke<void>("set_sharing_config", { config }),
  registerDevice: (name: string) => invoke<DeviceRecord>("register_device", { name }),
  getDevice: () => invoke<DeviceRecord | null>("get_device"),
  updateDevice: (device: DeviceRecord) => invoke<DeviceRecord>("update_device", { device }),
  pauseParticipation: () => invoke<DeviceRecord>("pause_participation"),
  resumeParticipation: () => invoke<DeviceRecord>("resume_participation"),
  removeDevice: () => invoke<void>("remove_device"),
  getDeviceStatus: () => invoke<string>("get_device_status"),
  getUtilization: () => invoke<ResourceUtilization>("get_utilization"),
  getUtilizationHistory: (limit = 60) =>
    invoke<Record<string, unknown>[]>("get_utilization_history", { limit }),
  getEarnings: () => invoke<EarningsSummary>("get_earnings"),
  listWorkloads: (limit = 50) => invoke<WorkloadRecord[]>("list_workloads", { limit }),
  listAuditEvents: (limit = 100) => invoke<AuditEvent[]>("list_audit_events", { limit }),
  simulateWorkload: () => invoke<WorkloadRecord>("simulate_workload"),
  getDiagnostics: () => invoke<Record<string, unknown>>("get_diagnostics"),
  checkUpdates: () => invoke<Record<string, unknown>>("check_updates"),
  exportData: () => invoke<string>("export_data"),
  completeOnboarding: () => invoke<void>("complete_onboarding"),
};
