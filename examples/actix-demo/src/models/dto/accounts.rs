// examples/actix-demo/src/models/dto/accounts.rs

use serde::Deserialize;

/// Update account request
///
/// `rename_all = "camelCase"` applies to all fields; an explicit
/// `#[serde(rename = "...")]` wins over it for that field.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAccountRequest {
    /// Login name, explicitly renamed to `userName` over `loginName`
    #[serde(rename = "userName")]
    pub login_name: String,
    /// Email address, camelCased to `emailAddress` by `rename_all`
    pub email_address: Option<String>,
    /// Whether the account is locked, camelCased to `isLocked` by `rename_all`
    pub is_locked: bool,
}
