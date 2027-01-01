// examples/actix-demo/src/models/entity/device.rs

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::models::entity::base::BaseEntity;

/// Device type
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceType {
    /// Light bulb
    Light,
    /// Thermostat
    Thermostat,
    /// Door lock
    Lock,
}

/// Device information
#[derive(Debug, Serialize)]
pub struct Device {
    /// Base entity fields (id, created_at, updated_at)
    #[serde(flatten)]
    pub base: BaseEntity,
    /// Device type
    pub device_type: DeviceType,
    /// Display name
    pub name: String,
    /// Whether the device is online
    pub online: bool,
    /// Last seen time (RFC 3339)
    pub last_seen_at: Option<DateTime<Utc>>,
}
