// examples/actix-demo/src/handlers/testcases/headers.rs
//
// Test case: per-route request headers declared with the `@header` doc tag.

use actix_web::{get, web};

use crate::models::dto::common::ApiResult;
use crate::models::entity::flag::FeatureFlag;

/// Export feature flags
///
/// Per-route headers declared with `@header`, merged with the global
/// `requestHeaders` from smart-doc.toml.
///
/// @header X-Trace-Id Trace ID used to correlate requests
/// @header X-Api-Key required API key issued by the console
/// @header X-Locale Locale code, e.g. `en-US`
#[get("/flags/export")]
pub async fn export_flags() -> web::Json<ApiResult<Vec<FeatureFlag>>> {
    unimplemented!()
}
