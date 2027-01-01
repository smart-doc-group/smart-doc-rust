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
