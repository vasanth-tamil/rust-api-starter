use sqlx::SqlitePool;
use std::time::Instant;

pub struct AppState {
    pub start_time: Instant,
    pub db: SqlitePool,
}
