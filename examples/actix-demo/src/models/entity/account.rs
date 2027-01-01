// examples/actix-demo/src/models/entity/account.rs

use serde::{Deserialize, Serialize};

/// Account information
#[derive(Debug, Serialize, Deserialize)]
pub struct Account {
    /// Account ID, serialized as `userId`
    #[serde(rename = "userId")]
    pub id: i64,
    /// Login name, serialized as `userName`
    #[serde(rename = "userName")]
    pub login_name: String,
    /// Account status, serialized as `accountStatus`
    #[serde(rename = "accountStatus")]
    pub status: AccountStatus,
}

/// Account status
#[derive(Debug, Serialize, Deserialize)]
pub enum AccountStatus {
    /// Active
    #[serde(rename = "active")]
    Active,
    /// Suspended
    #[serde(rename = "suspended")]
    Suspended,
}
