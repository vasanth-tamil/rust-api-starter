use axum::middleware;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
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
    let app_port = std::env::var("APP_PORT").unwrap_or("5000".into());
    let addr = format!("0.0.0.0:{app_port}");

    let state = Arc::new(AppState {
        start_time: Instant::now(),
        db: SqlitePoolOptions::new()
            .max_connections(5)
            .connect_with(
                SqliteConnectOptions::new()
                    .filename("todos.db")
                    .create_if_missing(true),
            )
            .await
            .expect("failed to connect to SQLite database"),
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
