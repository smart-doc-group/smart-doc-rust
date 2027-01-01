// examples/actix-demo/src/handlers/testcases/json_body.rs
//
// Test case: JSON body forms — simple DTO, enums, optional/default/skip fields,
// flattened base fields, map fields and time fields.

use actix_web::{post, put, web};

use crate::models::dto::common::ApiResult;
use crate::models::dto::devices::DeviceRegistration;
use crate::models::dto::users::{CreateUserReq, UserProfile};
use crate::models::entity::account::Account;
use crate::models::entity::device::Device;

/// Create a user
///
/// Typical create request: `#[serde(rename_all = "camelCase")]` on a
/// `Deserialize`-only DTO with an optional `u32` field.
#[post("/users")]
pub async fn create_user(_body: web::Json<CreateUserReq>) -> web::Json<ApiResult<Account>> {
    unimplemented!()
}

/// Update user profile
///
/// Simple JSON body with optional fields and a date field.
#[put("/users/profile")]
pub async fn update_profile(_body: web::Json<UserProfile>) -> web::Json<ApiResult<UserProfile>> {
    unimplemented!()
}

/// Register a device
///
/// JSON body with an enum, `#[serde(default)]` / `#[serde(skip)]` fields and
/// a map field; the response flattens the shared base entity fields.
#[post("/devices")]
pub async fn register_device(
    _body: web::Json<DeviceRegistration>,
) -> web::Json<ApiResult<Device>> {
    unimplemented!()
}
