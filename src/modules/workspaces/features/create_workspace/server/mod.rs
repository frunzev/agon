mod creation;
mod deletion;
mod names;

use std::sync::Arc;

use axum::Router;
use axum::routing::{delete, get, put};

use super::requests::{WORKSPACE, WORKSPACE_NAME, WORKSPACES};
use crate::shared::WorkspaceServer;

pub fn answer_requests<Server: WorkspaceServer>() -> Router<Arc<Server>> {
    Router::new()
        .route(
            WORKSPACES,
            get(creation::list_workspaces::<Server>)
                .post(creation::create_workspace::<Server>),
        )
        .route(WORKSPACE, delete(deletion::delete_workspace::<Server>))
        .route(WORKSPACE_NAME, put(names::rename_workspace::<Server>))
}
