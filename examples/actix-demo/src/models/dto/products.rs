// examples/actix-demo/src/models/dto/products.rs

use serde::{Deserialize, Serialize};

use crate::models::entity::product::ProductStatus;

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

/// Product search query
#[derive(Debug, Deserialize, Serialize)]
pub struct ProductQuery {
    /// Keyword matched against product names
    pub keyword: Option<String>,
    /// Stock status filter
    pub status: Option<ProductStatus>,
    /// Page number, starting from 1
    pub page: Option<i32>,
    /// Page size
    pub size: Option<i32>,
}
