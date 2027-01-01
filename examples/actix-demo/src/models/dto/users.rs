// examples/actix-demo/src/models/dto/users.rs

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// User profile
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserProfile {
    /// Display name
    pub nickname: String,
    /// Avatar URL
    pub avatar_url: Option<String>,
    /// Date of birth
    pub birth_date: Option<NaiveDate>,
    /// Biography
    pub bio: Option<String>,
}

/// Create user request
///
/// `rename_all = "camelCase"` turns `user_name` into `userName`;
/// `Option<u32>` marks the field as optional.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateUserReq {
    /// Username
    pub user_name: String,
    /// Email address
    pub email: String,
    /// Age (optional)
    pub age: Option<u32>,
}
