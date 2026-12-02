use axum::{routing::get, Router};
use std::sync::Arc;

use crate::app::state::AppState;
use crate::features::todo::controller::{
    create_todo, delete_todo, get_todo, list_todos, update_todo,
};

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/todos", get(list_todos).post(create_todo))
        .route(
            "/todos/{id}",
            get(get_todo).put(update_todo).delete(delete_todo),
        )
}
