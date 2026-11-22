use crate::state::AppState;
mod handlers;
mod models;
mod routes;
mod state;

#[tokio::main]
async fn main() {
    let state = AppState::new();
    let app = routes::app(state);
    let addr = "0.0.0.0:4000";

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    println!("Task BE is running on http://{}", addr);

    axum::serve(listener, app).await.unwrap();
}

// async fn list_tasks() -> Json<Vec<Task>> {
//     // let filter = params
//     //     .get("done")
//     //     .map_or("everything".to_string(), |v| format!("done={}", v));
//     // format!("Listening Tasks and filter: {}", filter)
//     Json(seed_tasks())
// }
// async fn create_tasks(Json(payload): Json<CreateTask>) -> (StatusCode, Json<Task>) {
//     let task = Task {
//         id: 99,
//         title: payload.title,
//         done: false,
//     };
//     (StatusCode::CREATED, Json(task))
// }
// async fn get_task(Path(id): Path<u32>) -> Result<Json<Task>, StatusCode> {
//     let tasks = seed_tasks();
//     tasks
//         .into_iter()
//         .find(|task| task.id == id)
//         .map(Json)
//         .ok_or(StatusCode::NOT_FOUND)
// }
