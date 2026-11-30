use std::sync::Arc;
use std::time::Instant;
use tokio::net::TcpListener;

mod app;
mod error;
mod features;
mod middlewares;
mod migrations;

use crate::app::state::AppState;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let app_port = std::env::var("APP_PORT").unwrap_or("5000".into());
    let addr = format!("0.0.0.0:{app_port}");

    let state = Arc::new(AppState {
        start_time: Instant::now(),
    });

    let app = features::health::route::router().with_state(state);

    let listener = TcpListener::bind(&addr).await.unwrap();
    println!("Listening on http://{}", addr);

    axum::serve(listener, app).await.unwrap();
}
