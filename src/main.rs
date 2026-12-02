use axum::middleware;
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
    });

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
