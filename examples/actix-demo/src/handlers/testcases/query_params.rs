// examples/actix-demo/src/handlers/testcases/query_params.rs
//
// Test case: query parameter forms — required, optional, enum and list filters.

use actix_web::{get, web};

use crate::models::dto::common::Page;
use crate::models::dto::orders::OrderSearchQuery;
use crate::models::entity::order::Order;

/// Search orders
///
/// Query object with a required `page` field and optional keyword, enum,
/// list and range filters.
#[get("/orders/search")]
pub async fn search_orders(_query: web::Query<OrderSearchQuery>) -> web::Json<Page<Order>> {
    unimplemented!()
}
