use axum::Router;
use axum::routing::put;

use super::workspace_protected_files::set_protected_files;
use crate::devices::SharedServer;
use crate::projects::shared::WORKSPACE_PROTECTED_FILES;

pub fn answer_requests() -> Router<SharedServer> {
    Router::new().route(WORKSPACE_PROTECTED_FILES, put(set_protected_files))
}
