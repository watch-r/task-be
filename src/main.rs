use axum::{
    Router,
    extract::{Path, Query},
    routing::get,
};
use std::collections::HashMap;

#[tokio::main]
async fn main() {
    let addr = "0.0.0.0:4000";
    let app = Router::new()
        .route("/", get(root))
        .route("/health", get(get_health))
        .route("/tasks", get(list_tasks).post(create_tasks))
        .route("/tasks/{id}", get(get_task));

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    println!("Task BE is running on http://{}", addr);

    axum::serve(listener, app).await.unwrap();
}

async fn root() -> &'static str {
    "Task BE is alive"
}

async fn get_health() -> &'static str {
    "OK"
}

async fn list_tasks(Query(params): Query<HashMap<String, String>>) -> String {
    let filter = params
        .get("done")
        .map_or("everything".to_string(), |v| format!("done={}", v));
    format!("Listening Tasks and filter: {}", filter)
}
async fn create_tasks() -> &'static str {
    "A task will be created here"
}
async fn get_task(Path(id): Path<u32>) -> String {
    format!("the task is {}", id)
}
