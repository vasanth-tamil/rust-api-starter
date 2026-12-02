use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Deserialize)]
pub struct TodoInput {
    pub title: String,
    #[serde(default)]
    pub completed: bool,
}

#[derive(FromRow, Serialize)]
pub struct Todo {
    pub id: i64,
    pub title: String,
    pub completed: bool,
}
