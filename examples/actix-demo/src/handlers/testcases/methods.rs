// examples/actix-demo/src/handlers/testcases/methods.rs
//
// Test case: HTTP method forms — bodyless handlers and one route bound to multiple methods.

use actix_web::{HttpResponse, delete, get, patch, put, route, web};

use crate::models::dto::common::ApiResult;

/// Ping
///
/// Bodyless `#[get]` endpoint.
#[get("/ping")]
pub async fn ping() -> HttpResponse {
    HttpResponse::Ok().finish()
}

/// Submit application
///
/// One route bound to multiple methods via `#[route(method = ..., method = ...)]`.
#[route("/applications", method = "GET", method = "POST")]
pub async fn submit_application() -> web::Json<ApiResult<String>> {
    unimplemented!()
}

/// Update application state
///
/// Bodyless `#[put]` endpoint.
#[put("/applications/state")]
pub async fn update_application_state() -> web::Json<ApiResult<String>> {
    unimplemented!()
}

/// Touch application state
///
/// Bodyless `#[patch]` endpoint.
#[patch("/applications/state")]
pub async fn touch_application_state() -> web::Json<ApiResult<String>> {
    unimplemented!()
}

/// Withdraw application
///
/// Bodyless `#[delete]` endpoint.
#[delete("/applications")]
pub async fn withdraw_application() -> HttpResponse {
    HttpResponse::NoContent().finish()
}
