// examples/actix-demo/src/models/entity/order.rs

use serde::{Deserialize, Serialize};

/// Order status
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    /// Waiting for payment
    Pending,
    /// Paid
    Paid,
    /// Cancelled
    Cancelled,
}

/// Order line item
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderItem {
    /// Product ID
    pub product_id: i64,
    /// Quantity
    pub quantity: i32,
    /// Unit price (in cents)
    pub unit_price_cents: i64,
}

/// Shipping address
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Address {
    /// Recipient name
    pub recipient: String,
    /// Phone number
    pub phone: String,
    /// City
    pub city: String,
    /// Street address
    pub street: String,
}

/// Order information
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Order {
    /// Order ID
    pub id: i64,
    /// Order status
    pub status: OrderStatus,
    /// Order line items
    pub items: Vec<OrderItem>,
    /// Total amount (in cents)
    pub total_cents: i64,
}
