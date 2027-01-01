//! Example actix-web project: demonstrates smart-doc-rust route extraction for actix-web

use actix_web::{
    App, HttpResponse, HttpServer, Responder, delete, get, post, route, web,
};
use serde::{Deserialize, Serialize};

/// Product information
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Product {
    /// Product ID
    pub id: i64,
    /// Product name
    /// @example "Mechanical Keyboard"
    pub product_name: String,
    /// Price (in cents)
    pub price_cents: i64,
    /// Stock status
    pub status: ProductStatus,
    /// Tag list
    pub tags: Vec<String>,
}

/// Product status
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProductStatus {
    /// On sale
    OnSale,
    /// Off shelf
    OffShelf,
}

/// Create or update product request
#[derive(Debug, Deserialize)]
pub struct SaveProductRequest {
    /// Product name
    pub product_name: String,
    /// Price (in cents)
    pub price_cents: i64,
    /// Tag list
    pub tags: Vec<String>,
}

/// List products
///
/// Supports filtering by status.
/// @since 1.0.0
#[get("/api/products")]
pub async fn list_products() -> impl Responder {
    HttpResponse::Ok().json(Vec::<Product>::new())
}

/// Create a product
#[post("/api/products")]
pub async fn create_product(_body: web::Json<SaveProductRequest>) -> impl Responder {
    HttpResponse::Created().json(())
}

/// Get product detail
///
/// @param id Product ID
/// @return Product information
#[get("/api/products/{id}")]
pub async fn get_product(_path: web::Path<i64>) -> impl Responder {
    HttpResponse::Ok().json(())
}

/// Fully or partially update a product
///
/// @param id Product ID
#[route("/api/products/{id}", method = "PUT", method = "PATCH")]
pub async fn save_product(
    _path: web::Path<i64>,
    _body: web::Json<SaveProductRequest>,
) -> impl Responder {
    HttpResponse::Ok().json(())
}

/// Delete a product
///
/// @param id Product ID
#[delete("/api/products/{id}")]
pub async fn delete_product(_path: web::Path<i64>) -> impl Responder {
    HttpResponse::NoContent().finish()
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .service(list_products)
            .service(create_product)
            .service(get_product)
            .service(save_product)
            .service(delete_product)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
