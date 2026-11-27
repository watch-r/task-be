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
