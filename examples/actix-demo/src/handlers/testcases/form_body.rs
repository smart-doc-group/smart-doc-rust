// examples/actix-demo/src/handlers/testcases/form_body.rs
//
// Test case: url-encoded form bodies submitted with `web::Form<T>`.

use actix_web::{post, web};

use crate::models::dto::auth::LoginForm;
use crate::models::dto::common::ApiResult;

/// Login with form data
///
/// `web::Form<T>` submits `application/x-www-form-urlencoded` data; the
/// generated docs use the form content type and a url-encoded request example.
#[post("/auth/login")]
pub async fn login(_form: web::Form<LoginForm>) -> web::Json<ApiResult<String>> {
    unimplemented!()
}
