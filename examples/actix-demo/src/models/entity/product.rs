// examples/actix-demo/src/models/entity/product.rs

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
