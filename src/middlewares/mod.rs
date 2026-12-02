use axum::{body::Body, http::Request, middleware::Next, response::Response};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::{
    fs::{self, OpenOptions},
    io::AsyncWriteExt,
};

pub async fn request_logger(request: Request<Body>, next: Next) -> Response {
    let method = request.method().to_string();
    let path = request.uri().path().to_string();
    let started_at = std::time::Instant::now();
    let response = next.run(request).await;

    let timestamp = match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => duration.as_millis(),
        Err(error) => {
            eprintln!("Failed to obtain request log timestamp: {error}");
            return response;
        }
    };
    let log_entry = format!(
        "{timestamp} type={method} path={path} status={} duration_ms={}\n",
        response.status().as_u16(),
        started_at.elapsed().as_millis()
    );

    if let Err(error) = append_log(&log_entry).await {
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
    file.write_all(entry.as_bytes()).await
}
