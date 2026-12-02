use sqlx::SqlitePool;

const SAMPLE_TODOS: [(&str, bool); 3] = [
    ("Buy groceries", false),
    ("Read Rust documentation", false),
    ("Set up SQLite migrations", true),
];

pub(super) async fn run(pool: &SqlitePool) -> Result<u64, sqlx::Error> {
    let mut transaction = pool.begin().await?;
    let mut inserted = 0;

    for (title, completed) in SAMPLE_TODOS {
        let result = sqlx::query(
            "INSERT INTO todos (title, completed)
             SELECT ?, ?
             WHERE NOT EXISTS (
                 SELECT 1 FROM todos WHERE title = ? AND completed = ?
             )",
        )
        .bind(title)
        .bind(completed)
        .bind(title)
        .bind(completed)
        .execute(&mut *transaction)
        .await?;

        inserted += result.rows_affected();
    }

    transaction.commit().await?;
    Ok(inserted)
}

#[cfg(test)]
mod tests {
    use sqlx::sqlite::SqlitePoolOptions;

    use crate::migrations;

    #[tokio::test]
    async fn seeding_is_idempotent() -> Result<(), sqlx::Error> {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await?;
        migrations::run(&pool).await?;

        assert_eq!(super::run(&pool).await?, 3);
        assert_eq!(super::run(&pool).await?, 0);

        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM todos")
            .fetch_one(&pool)
            .await?;
        assert_eq!(count, 3);

        Ok(())
    }
}
