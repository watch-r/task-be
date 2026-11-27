use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Clone, Serialize, ToSchema)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub done: bool,
}

#[derive(Deserialize, ToSchema)]
pub struct CreateTask {
    pub title: String,
}

#[derive(Deserialize, ToSchema)]
pub struct UpdateTask {
    // used option because we can either update the value or do not update it. so the answer is update or none
    pub title: Option<String>,
    pub done: Option<bool>,
}
