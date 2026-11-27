use axum::{Router, routing::get};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::handlers::tasks;
use crate::models::{CreateTask, Task, UpdateTask};
use crate::state::AppState;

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
        .route("/health", get(health))
        .route("/tasks", get(tasks::list).post(tasks::create))
        .route(
            "/tasks/{id}",
            get(tasks::get_one)
                .delete(tasks::delete)
                .patch(tasks::update),
        )
        .merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .with_state(state)
}

#[utoipa::path(
    get,
    path = "/health",
    tag = "Health",
    responses(
        (status = 200, description = "Service is healthy", body = String)
    )
)]
async fn health() -> &'static str {
    "OK"
}
