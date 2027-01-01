// examples/actix-demo/src/models/dto/flags.rs

use serde::Deserialize;

/// Feature flag update request
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlagUpdate {
    /// Whether the flag is enabled
    pub enabled: bool,
    /// Rollout percentage (0-100), keeps the current value when omitted
    pub rollout_percent: Option<u8>,
}
