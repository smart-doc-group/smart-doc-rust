// examples/actix-demo/src/handlers/testcases/path_variables.rs
//
// Test case: path variable forms — struct-typed `web::Path<T>`, multiple variables
// and mixed static/dynamic segments.

use actix_web::{get, web};

use crate::models::dto::common::ApiResult;
use crate::models::dto::files::FileVersionPath;

/// Download a file version
///
/// Path variables typed by the `web::Path<FileVersionPath>` struct: the variable
/// types and descriptions come from the struct fields.
///
/// @return Signed download URL
#[get("/files/{file_id}/versions/{version}")]
pub async fn download_file_version(
    _path: web::Path<FileVersionPath>,
) -> web::Json<ApiResult<String>> {
    unimplemented!()
}

/// Get a review of an item
///
/// Adjacent static and dynamic segments with two integer path variables
/// described with `@param`.
///
/// @param item_id Item ID
/// @param review_id Review ID
#[get("/items/{item_id}/reviews/{review_id}")]
pub async fn get_review(_path: web::Path<(i64, i64)>) -> web::Json<ApiResult<String>> {
    unimplemented!()
}
