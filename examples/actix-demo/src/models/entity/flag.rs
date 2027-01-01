// examples/actix-demo/src/models/entity/flag.rs

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Feature flag
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeatureFlag {
    /// Flag name
    pub name: String,
    /// Whether the flag is enabled
    pub enabled: bool,
    /// Rollout percentage (0-100)
    pub rollout_percent: u8,
    /// Last modified time (RFC 3339)
    pub updated_at: DateTime<Utc>,
}

/// Maintenance mode
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MaintenanceMode {
    /// Service running normally
    Off,
    /// Read-only maintenance window
    ReadOnly,
    /// Full maintenance
    Full,
}
