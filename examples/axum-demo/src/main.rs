//! Example axum project: demonstrates smart-doc-rust documentation generation

use axum::Json;
use axum::Router;
use axum::routing::get;
use serde::{Deserialize, Serialize};

/// User information
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct User {
    /// User ID
    pub id: i64,
    /// Username
    /// @example "alice"
    pub user_name: String,
    /// Email address (optional)
    pub email: Option<String>,
}

/// Create user request
#[derive(Debug, Deserialize)]
pub struct CreateUserRequest {
    /// Username
    pub user_name: String,
    /// Email address
    pub email: Option<String>,
}

/// User status
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UserStatus {
    /// Active
    Active,
    /// Disabled
    Disabled,
}

/// List users
///
/// Supports paginated queries over all users.
/// @since 1.0.0
pub async fn list_users() -> Json<Vec<User>> {
    Json(Vec::new())
}

/// Create a user
pub async fn create_user(_body: Json<CreateUserRequest>) -> Json<User> {
    unimplemented!()
}

/// Get user detail
///
/// @param id User ID
/// @return User information
pub async fn get_user() -> Json<User> {
    unimplemented!()
}

/// Delete a user
///
/// @param id User ID
#[deprecated]
pub async fn delete_user() -> Json<()> {
    unimplemented!()
}

/// Build the router
pub fn app() -> Router {
    Router::new()
        .route("/api/users", get(list_users).post(create_user))
        .route("/api/users/{id}", get(get_user).delete(delete_user))
}
