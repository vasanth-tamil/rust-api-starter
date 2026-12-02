pub mod seeders;
mod tables;

use sqlx::SqlitePool;

pub async fn run(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    tables::run(pool).await
}
