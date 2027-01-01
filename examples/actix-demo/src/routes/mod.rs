// examples/actix-demo/src/routes/mod.rs
//
// Route table: mounts the annotation-based handlers.
// URL + method are declared by `#[get]` / `#[post]` / `#[route]` / `#[delete]`
// on the handler functions themselves; this module only decides how they are nested.

use actix_web::web;

use crate::handlers;

/// Mount every route. Shared by `main.rs`.
pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api")
            // Static paths must be registered before "/products/{id}".
            .service(handlers::products::list_products)
            .service(handlers::products::search_products)
            .service(handlers::products::create_product)
            .service(handlers::products::save_product)
            .service(handlers::products::get_product)
            .service(handlers::products::delete_product)
            .service(handlers::orders::create_order)
            .service(handlers::orders::get_order)
            .service(handlers::orders::get_order_item),
    );
}
