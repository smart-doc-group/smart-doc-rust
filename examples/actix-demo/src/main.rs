// examples/actix-demo/src/main.rs — Actix-web bootstrap

use actix_web::{App, HttpServer};

use actix_demo::configure_app;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| App::new().configure(configure_app))
        .bind(("127.0.0.1", 8080))?
        .run()
        .await
}
