use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};
use std::sync::Arc;

use crate::app::state::AppState;
use crate::error::AppError;
use crate::features::health::model::HealthResponse;

pub async fn health_check(State(state): State<Arc<AppState>>) -> Result<impl IntoResponse, AppError> {
    let payload = HealthResponse {
        status: "ok",
        uptime_seconds: state.start_time.elapsed().as_secs(),
    };
    Ok((StatusCode::OK, Json(payload)))
}

pub async fn route_not_found() -> Result<(), AppError> {
    Err(AppError::NotFound)
}
