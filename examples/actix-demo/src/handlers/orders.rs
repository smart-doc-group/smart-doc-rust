// examples/actix-demo/src/handlers/orders.rs

use actix_web::{get, post, web};

use crate::models::dto::common::ApiResult;
use crate::models::dto::orders::CreateOrderRequest;
use crate::models::entity::order::{Order, OrderItem};

/// Create an order
#[post("/orders")]
pub async fn create_order(_body: web::Json<CreateOrderRequest>) -> web::Json<ApiResult<Order>> {
    unimplemented!()
}

/// Get order detail
///
/// @param id Order ID
#[get("/orders/{id}")]
pub async fn get_order(_path: web::Path<i64>) -> web::Json<ApiResult<Order>> {
    unimplemented!()
}

/// Get a line item of an order
///
/// @param order_id Order ID
/// @param item_id Line item ID
#[get("/orders/{order_id}/items/{item_id}")]
pub async fn get_order_item(_path: web::Path<(i64, i64)>) -> web::Json<ApiResult<OrderItem>> {
    unimplemented!()
}
