// examples/actix-demo/src/handlers/testcases/serde_rename.rs
//
// Test case: `#[serde(rename = "...")]` renames on fields and enum variants,
// and the precedence of field-level `rename` over container `rename_all`.

use actix_web::{get, put, web};

use crate::models::dto::accounts::UpdateAccountRequest;
use crate::models::dto::common::ApiResult;
use crate::models::entity::account::Account;

/// Get account detail
///
/// Field-level `#[serde(rename = "...")]` renames (`id` -> `userId`,
/// `login_name` -> `userName`, `status` -> `accountStatus`) are reflected
/// in both the field table and the JSON example.
///
/// @param id Account ID
#[get("/accounts/{id}")]
pub async fn get_account(_path: web::Path<i64>) -> web::Json<ApiResult<Account>> {
    unimplemented!()
}

/// Update account
///
/// Request body mixes `rename_all = "camelCase"` with an explicit
/// `#[serde(rename = "userName")]` override on `login_name`.
///
/// @param id Account ID
#[put("/accounts/{id}")]
pub async fn update_account(
    _path: web::Path<i64>,
    _body: web::Json<UpdateAccountRequest>,
) -> web::Json<ApiResult<Account>> {
    unimplemented!()
}
