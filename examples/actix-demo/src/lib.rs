// examples/actix-demo/src/lib.rs
//
// Library entry point. `main.rs` mounts the app through `configure_app`,
// mirroring the layered layout used by real actix-web projects.

pub mod handlers;
pub mod models;
pub mod routes;

/// Core application configuration shared by `main.rs`.
pub fn configure_app(cfg: &mut actix_web::web::ServiceConfig) {
    routes::configure(cfg);
}
