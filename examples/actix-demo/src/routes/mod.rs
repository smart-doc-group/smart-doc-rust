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
            // Static paths must be registered before dynamic ones ("/products/{id}", "/orders/{id}").
            .service(handlers::products::list_products)
            .service(handlers::products::search_products)
            .service(handlers::products::create_product)
            .service(handlers::products::save_product)
            .service(handlers::products::get_product)
            .service(handlers::products::delete_product)
            .service(handlers::orders::create_order)
            .service(handlers::testcases::query_params::search_orders)
            .service(handlers::testcases::responses::list_orders_paged)
            .service(handlers::orders::get_order)
            .service(handlers::orders::get_order_item)
            // Test cases covering common REST API forms
            .service(handlers::testcases::methods::ping)
            .service(handlers::testcases::methods::submit_application)
            .service(handlers::testcases::methods::update_application_state)
            .service(handlers::testcases::methods::touch_application_state)
            .service(handlers::testcases::methods::withdraw_application)
            .service(handlers::testcases::path_variables::download_file_version)
            .service(handlers::testcases::path_variables::get_review)
            .service(handlers::testcases::json_body::create_user)
            .service(handlers::testcases::json_body::update_profile)
            .service(handlers::testcases::json_body::register_device)
            .service(handlers::testcases::responses::get_version)
            .service(handlers::testcases::responses::get_maintenance_mode)
            .service(handlers::testcases::responses::list_flags)
            .service(handlers::testcases::headers::export_flags)
            .service(handlers::testcases::responses::get_flag)
            .service(handlers::testcases::responses::set_flag)
            .service(handlers::testcases::circular::category_tree)
            .service(handlers::testcases::form_body::login)
            .service(handlers::testcases::serde_rename::get_account)
            .service(handlers::testcases::serde_rename::update_account),
    );
}
