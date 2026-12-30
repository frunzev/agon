use axum::Router;
use axum::routing::{delete, get, post};

use super::project_deletion::delete_project;
use super::projects::{
    add_repository, list_projects, remove_repository, save_project,
};
use crate::devices::SharedServer;
use crate::projects::shared::{PROJECT, PROJECT_REPOSITORIES, PROJECTS};

pub fn answer_requests() -> Router<SharedServer> {
    Router::new()
        .route(PROJECTS, get(list_projects).post(save_project))
        .route(PROJECT, delete(delete_project))
        .route(
            PROJECT_REPOSITORIES,
            post(add_repository).delete(remove_repository),
        )
}
