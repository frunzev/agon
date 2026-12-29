mod last_clients;
mod members;
mod workspace_keys;

use std::sync::Arc;

use axum::Router;
use axum::routing::{delete, post, put};

use super::requests::{WORKSPACE_DEVICE, WORKSPACE_DEVICES, WORKSPACE_KEY};
use crate::shared::WorkspaceServer;

pub use last_clients::refuse_last_client;
pub use workspace_keys::{
    ask_for_new_keys, current_key_generation, grant_workspace,
    refuse_unread_keys, require_current_key,
};

pub fn answer_requests<Server: WorkspaceServer>() -> Router<Arc<Server>> {
    Router::new()
        .route(
            WORKSPACE_DEVICES,
            post(members::add_workspace_device::<Server>),
        )
        .route(
            WORKSPACE_DEVICE,
            delete(members::remove_workspace_device::<Server>),
        )
        .route(
            WORKSPACE_KEY,
            put(workspace_keys::change_workspace_key::<Server>),
        )
}
