mod create_todos;

use sqlx::SqlitePool;

pub(super) async fn run(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    create_todos::run(pool).await
}
