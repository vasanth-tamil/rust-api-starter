use axum::middleware;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::SqlitePool;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Instant;
use tokio::net::TcpListener;
use tower_http::compression::CompressionLayer;

mod app;
mod error;
mod features;
mod middlewares;
mod migrations;
mod routes;

use crate::app::state::AppState;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let mut args = std::env::args().skip(1);
    let command = args.next();

    if args.next().is_some() {
        eprintln!("Usage: cargo run [migrate|seed]");
        std::process::exit(2);
    }

    match command.as_deref() {
        Some("migrate") => {
            let db = database_pool().await;
            migrations::run(&db)
                .await
                .expect("failed to run database migrations");
            println!("Database migrations completed.");
            return;
        }
        Some("seed") => {
            let db = database_pool().await;
            migrations::run(&db)
                .await
                .expect("failed to run database migrations");
            let inserted = migrations::seeders::run(&db)
                .await
                .expect("failed to seed database");
            println!("Seeded {inserted} todo(s).");
            return;
        }
        Some(command) => {
            eprintln!("Unknown command: {command}. Usage: cargo run [migrate|seed]");
            std::process::exit(2);
        }
        None => {}
    }

    let app_port = std::env::var("APP_PORT").unwrap_or("5000".into());
    let app_host = std::env::var("APP_HOST").unwrap_or("127.0.0.1".into());
    let addr = format!("{app_host}:{app_port}");

    let state = Arc::new(AppState {
        start_time: Instant::now(),
        db: database_pool().await,
    });

    migrations::run(&state.db)
        .await
        .expect("failed to initialize SQLite schema");

    let app = routes::router()
        .layer(CompressionLayer::new())
        .layer(middleware::from_fn(
            middlewares::request_logger::request_logger,
        ))
        .with_state(state);

    let listener = TcpListener::bind(&addr).await.unwrap();
    println!("Listening on http://{}", addr);

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .unwrap();
}

async fn database_pool() -> SqlitePool {
    SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(
            SqliteConnectOptions::new()
                .filename("todos.db")
                .create_if_missing(true),
        )
        .await
        .expect("failed to connect to SQLite database")
}
