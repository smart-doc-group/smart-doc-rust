// examples/actix-demo/src/handlers/testcases/responses.rs
//
// Test case: response forms — primitive, enum, list, single object and
// `Result<Json<T>, E>` handler return types.

use actix_web::{get, put, web};

use crate::models::dto::common::{ApiError, ApiResult, Page};
use crate::models::dto::flags::FlagUpdate;
use crate::models::entity::flag::{FeatureFlag, MaintenanceMode};
use crate::models::entity::order::Order;

/// Get server version
///
/// Primitive JSON response (`Json<String>` carries no documented fields).
#[get("/meta/version")]
pub async fn get_version() -> web::Json<String> {
    unimplemented!()
}

/// Get maintenance mode
///
/// Enum JSON response.
#[get("/meta/maintenance")]
pub async fn get_maintenance_mode() -> web::Json<MaintenanceMode> {
    unimplemented!()
}

/// List feature flags
///
/// JSON array response (`Vec<T>` unwraps to the item schema).
#[get("/flags")]
pub async fn list_flags() -> web::Json<Vec<FeatureFlag>> {
    unimplemented!()
}

/// Get feature flag
///
/// @param name Flag name
#[get("/flags/{name}")]
pub async fn get_flag(_path: web::Path<String>) -> web::Json<FeatureFlag> {
    unimplemented!()
}

/// List orders with a nested generic wrapper
///
/// `ApiResult<Page<T>>` substitutes `T` through both generic layers.
#[get("/orders/paged")]
pub async fn list_orders_paged() -> web::Json<ApiResult<Page<Order>>> {
    unimplemented!()
}

/// Enable or disable a feature flag
///
/// Returns `Result<Json<T>, E>`, which is unwrapped to the response schema.
///
/// @param name Flag name
#[put("/flags/{name}")]
pub async fn set_flag(
    _path: web::Path<String>,
    _body: web::Json<FlagUpdate>,
) -> Result<web::Json<ApiResult<FeatureFlag>>, ApiError> {
    unimplemented!()
}
