mod todos;

use sqlx::SqlitePool;

pub async fn run(pool: &SqlitePool) -> Result<u64, sqlx::Error> {
    todos::run(pool).await
}
