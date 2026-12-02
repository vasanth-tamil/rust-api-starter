use axum::{
    body::Body,
    extract::ConnectInfo,
    http::{header::USER_AGENT, Request},
    middleware::Next,
    response::Response,
};
use std::net::SocketAddr;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::{
    fs::{self, OpenOptions},
    io::AsyncWriteExt,
};

use super::log_entry::LogEntry;

pub async fn request_logger(request: Request<Body>, next: Next) -> Response {
    let method = request.method().to_string();
    let path = request.uri().path().to_string();
    let ip_address = request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|ConnectInfo(address)| address.ip().to_string())
        .unwrap_or_else(|| "unknown".to_string());
    let user_agent = request
        .headers()
        .get(USER_AGENT)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let started_at = std::time::Instant::now();
    let response = next.run(request).await;

    let timestamp = match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => duration.as_millis(),
        Err(error) => {
            eprintln!("Failed to obtain request log timestamp: {error}");
            return response;
        }
    };
    let log_entry = LogEntry::new(
        timestamp,
        method,
        path,
        ip_address,
        user_agent.as_deref(),
        response.status().as_u16(),
        started_at.elapsed().as_millis(),
    );

    if let Err(error) = append_log(&log_entry.to_string()).await {
        eprintln!("Failed to write request log: {error}");
    }

    response
}

async fn append_log(entry: &str) -> std::io::Result<()> {
    fs::create_dir_all("logs").await?;
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("logs/requests.log")
        .await?;
    file.write_all(entry.as_bytes()).await?;
    file.write_all(b"\n").await
}
