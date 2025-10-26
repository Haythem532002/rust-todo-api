mod error;
mod handlers;
mod models;
mod state;

use actix_web::{middleware::Logger, web, App, HttpServer};
use state::AppState;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();

    let state = web::Data::new(AppState { todos: std::sync::Mutex::new(vec![]) });

    println!("starting on http://127.0.0.1:8020");

    HttpServer::new(move || {
        App::new()
            .app_data(state.clone())
            .wrap(Logger::default()) // request/response logs
            .service(handlers::health)
            .service(handlers::list_todos)
            .service(handlers::get_todo)
            .service(handlers::create_todo)
            .service(handlers::update_todo)
            .service(handlers::delete_todo)
            // example of scoping routes under /api
            .service(
                web::scope("/api")
                    .service(handlers::list_todos)
            )
    })
    .bind(("127.0.0.1", 8020))?
    .run()
    .await
}
