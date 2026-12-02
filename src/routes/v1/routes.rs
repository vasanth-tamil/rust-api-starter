use axum::Router;
use std::sync::Arc;

use crate::app::state::AppState;
use crate::features::health::route as health;
use crate::features::todo::route as todo;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .merge(health::router())
        .merge(todo::router())
        .fallback(crate::routes::route_not_found)
}
