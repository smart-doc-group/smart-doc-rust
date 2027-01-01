// examples/actix-demo/src/models/dto/auth.rs

use serde::Deserialize;

/// Login form submitted as `application/x-www-form-urlencoded`
#[derive(Debug, Deserialize)]
pub struct LoginForm {
    /// Username
    pub username: String,
    /// Password
    pub password: String,
    /// Whether to keep the session for 30 days
    pub remember_me: Option<bool>,
}
