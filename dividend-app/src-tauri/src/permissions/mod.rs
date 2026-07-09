use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ResourceLimits {
    pub max_cpu_percent: f32,
    pub max_ram_bytes: u64,
    pub max_storage_bytes: u64,
    pub max_bandwidth_mbps: f32,
    pub allowed_hours_start: Option<u8>,
    pub allowed_hours_end: Option<u8>,
    pub battery_only: bool,
    pub idle_only: bool,
    pub max_temperature_celsius: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SharingConfig {
    pub share_cpu: bool,
    pub share_gpu: bool,
    pub share_ram: bool,
    pub share_storage: bool,
    pub share_network: bool,
    pub limits: ResourceLimits,
}

impl Default for SharingConfig {
    fn default() -> Self {
        Self {
            share_cpu: false,
            share_gpu: false,
            share_ram: false,
            share_storage: false,
            share_network: false,
            limits: ResourceLimits {
                max_cpu_percent: 50.0,
                max_ram_bytes: 4 * 1024 * 1024 * 1024,
                max_storage_bytes: 50 * 1024 * 1024 * 1024,
                max_bandwidth_mbps: 10.0,
                allowed_hours_start: None,
                allowed_hours_end: None,
                battery_only: false,
                idle_only: true,
                max_temperature_celsius: Some(85.0),
            },
        }
    }
}

pub fn is_sharing_allowed(config: &SharingConfig) -> bool {
    config.share_cpu
        || config.share_gpu
        || config.share_ram
        || config.share_storage
        || config.share_network
}

pub fn within_allowed_hours(config: &SharingConfig) -> bool {
    let (Some(start), Some(end)) = (config.limits.allowed_hours_start, config.limits.allowed_hours_end)
    else {
        return true;
    };
    let hour = chrono::Local::now().hour() as u8;
    if start <= end {
        hour >= start && hour < end
    } else {
        hour >= start || hour < end
    }
}

use chrono::Timelike;
