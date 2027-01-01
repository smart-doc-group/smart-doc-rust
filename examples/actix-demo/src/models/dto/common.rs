// examples/actix-demo/src/models/dto/common.rs
//
// Shared DTO wrappers: generic result envelope, pagination container and error payload.

use serde::Serialize;

/// Common API response wrapper
#[derive(Debug, Serialize)]
pub struct ApiResult<T> {
    /// Whether the request succeeded
    pub success: bool,
    /// Error message when the request fails
    pub message: String,
    /// Response payload
    pub data: T,
    /// Error code
    pub code: String,
}

/// API error payload
#[derive(Debug, Serialize)]
pub struct ApiError {
    /// Error code
    pub code: String,
    /// Error message
    pub message: String,
}

/// Paginated result
#[derive(Debug, Serialize)]
pub struct Page<T> {
    /// Current page number
    pub page: i32,
    /// Page size
    pub size: i32,
    /// Total number of records
    pub total: i64,
    /// Records on this page
    pub list: Vec<T>,
}
