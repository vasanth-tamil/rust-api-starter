use axum::{routing::get, Router};
use std::sync::Arc;

use crate::app::state::AppState;
use crate::features::health::controller::{health_check, route_not_found};

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/health", get(health_check))
        .fallback(route_not_found)
}
