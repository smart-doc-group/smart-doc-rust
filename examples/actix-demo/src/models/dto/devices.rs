// examples/actix-demo/src/models/dto/devices.rs

use std::collections::HashMap;

use serde::Deserialize;

use crate::models::entity::device::DeviceType;

/// Device registration request
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceRegistration {
    /// Display name
    pub name: String,
    /// Device type
    pub device_type: DeviceType,
    /// Hardware serial number
    /// @example "SN-001"
    pub serial: String,
    /// Firmware version, defaults to `1.0.0`
    #[serde(default)]
    pub firmware_version: Option<String>,
    /// Room the device is placed in
    pub room: Option<String>,
    /// Capability flags keyed by capability name
    pub capabilities: HashMap<String, String>,
    /// Internal pairing token (not part of the API)
    #[serde(skip)]
    pub pairing_token: String,
}
