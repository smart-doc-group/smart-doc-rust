// examples/actix-demo/src/handlers/products.rs

use actix_web::{HttpResponse, Responder, delete, get, post, route, web};

use crate::models::dto::common::Page;
use crate::models::dto::products::{ProductQuery, SaveProductRequest};
use crate::models::entity::product::Product;

/// List products
///
/// Supports filtering by status.
/// @since 1.0.0
#[get("/products")]
pub async fn list_products() -> web::Json<Vec<Product>> {
    web::Json(Vec::new())
}

/// Search products
///
/// Paginated search with optional filters.
#[get("/products/search")]
pub async fn search_products(_query: web::Query<ProductQuery>) -> web::Json<Page<Product>> {
    unimplemented!()
}

/// Create a product
#[post("/products")]
pub async fn create_product(_body: web::Json<SaveProductRequest>) -> web::Json<Product> {
    unimplemented!()
}

/// Get product detail
///
/// @param id Product ID
/// @return Product information
#[get("/products/{id}")]
pub async fn get_product(_path: web::Path<i64>) -> web::Json<Product> {
    unimplemented!()
}

/// Fully or partially update a product
///
/// @param id Product ID
#[route("/products/{id}", method = "PUT", method = "PATCH")]
pub async fn save_product(
    _path: web::Path<i64>,
    _body: web::Json<SaveProductRequest>,
) -> web::Json<Product> {
    unimplemented!()
}

/// Delete a product
///
/// @param id Product ID
#[delete("/products/{id}")]
pub async fn delete_product(_path: web::Path<i64>) -> impl Responder {
    HttpResponse::NoContent().finish()
}
