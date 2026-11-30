use axum::{routing::get, Router};
use std::sync::Arc;

use crate::app::state::AppState;
use crate::features::health::controller::health_check;

pub fn router() -> Router<Arc<AppState>> {
    Router::new().route("/health", get(health_check))
}
