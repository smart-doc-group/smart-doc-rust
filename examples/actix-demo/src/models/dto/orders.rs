// examples/actix-demo/src/models/dto/orders.rs

use serde::Deserialize;

use crate::models::entity::order::{Address, OrderItem, OrderStatus};

/// Create order request
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateOrderRequest {
    /// Buyer user ID
    pub user_id: i64,
    /// Order line items
    pub items: Vec<OrderItem>,
    /// Shipping address
    pub shipping_address: Address,
    /// Initial order status
    pub status: OrderStatus,
    /// Note from the buyer
    pub remark: Option<String>,
}

/// Order search query
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderSearchQuery {
    /// Keyword matched against order remarks
    pub keyword: Option<String>,
    /// Order status filter
    pub status: Option<OrderStatus>,
    /// Tag filter (repeatable)
    pub tags: Option<Vec<String>>,
    /// Minimum total amount (in cents)
    pub min_total_cents: Option<i64>,
    /// Page number, starting from 1
    pub page: i32,
    /// Page size
    pub size: Option<i32>,
}
