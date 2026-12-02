use axum::Router;
use std::sync::Arc;

use crate::app::state::AppState;
use crate::features::health::route;

pub fn router() -> Router<Arc<AppState>> {
    Router::new().nest("/api/v1", api_v1_router())
}

fn api_v1_router() -> Router<Arc<AppState>> {
    Router::new().merge(route::router())
}
