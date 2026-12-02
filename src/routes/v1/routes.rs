use axum::Router;
use std::sync::Arc;

use crate::app::state::AppState;
use crate::features::health::route as health;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .merge(health::router())
        .fallback(crate::routes::route_not_found)
}
