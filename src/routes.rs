use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use axum::{Router, routing::get};
use utoipa::OpenApi;
use utoipa_scalar::{Scalar, Servable};

use crate::handlers::tasks;
use crate::models::{CreateTask, Task, UpdateTask};
use crate::state::AppState;

#[utoipa::path(
    get,
    path = "/health",
    tag = "Health",
    responses(
        (status = 200, description = "Service is healthy", body = str)
    )
)]
async fn health() -> &'static str {
    "OK"
}

#[derive(OpenApi)]
#[openapi(
    paths(
        health,
        tasks::create,
        tasks::list,
        tasks::get_one,
        tasks::update,
        tasks::delete,
    ),
    components(
        schemas(Task, CreateTask, UpdateTask)
    ),
    tags(
        (name = "Health", description = "Service health check"),
        (name = "Tasks", description = "Task management endpoints")
    )
)]
pub struct ApiDoc;

pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/favicon.ico", get(favicon))
        .route("/health", get(health))
        .route("/tasks", get(tasks::list).post(tasks::create))
        .route(
            "/tasks/{id}",
            get(tasks::get_one)
                .delete(tasks::delete)
                .patch(tasks::update),
        )
        // Serves Scalar UI at /docs
        .merge(Scalar::with_url("/docs", ApiDoc::openapi()))
        .with_state(state)
}

async fn favicon() -> impl IntoResponse {
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "image/x-icon")],
        include_bytes!("../assets/favicon.ico").as_slice(),
    )
}
