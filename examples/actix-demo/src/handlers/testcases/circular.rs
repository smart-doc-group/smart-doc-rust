// examples/actix-demo/src/handlers/testcases/circular.rs
//
// Test case: circular reference — a self-referencing tree model.

use actix_web::{get, web};

use crate::models::dto::common::ApiResult;
use crate::models::entity::category::Category;

/// Get category tree
///
/// Self-referencing model (`Category` contains `Vec<Category>`); expansion
/// stops at the first self-reference.
#[get("/categories/tree")]
pub async fn category_tree() -> web::Json<ApiResult<Category>> {
    unimplemented!()
}
