use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};
use std::sync::Arc;

use crate::app::state::AppState;
use crate::features::health::model::HealthResponse;

pub async fn health_check(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let payload = HealthResponse {
        status: "ok",
        uptime_seconds: state.start_time.elapsed().as_secs(),
    };
    (StatusCode::OK, Json(payload))
}
