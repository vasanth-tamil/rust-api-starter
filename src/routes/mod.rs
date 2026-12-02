use axum::Router;
use std::sync::Arc;

use crate::app::state::AppState;
use crate::error::AppError;

pub mod v1;
pub mod v2;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .nest("/api/v1", v1::routes::router())
        .nest("/api/v2", v2::routes::router())
        .fallback(route_not_found)
}

pub async fn route_not_found() -> Result<(), AppError> {
    Err(AppError::NotFound)
}
