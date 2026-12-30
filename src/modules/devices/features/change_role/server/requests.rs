use axum::Router;
use axum::routing::put;

use super::device_role_changes::change_device_role;
use crate::devices::shared::DEVICE_ROLE;
use crate::devices::shared::SharedServer;

pub fn answer_requests() -> Router<SharedServer> {
    Router::new().route(DEVICE_ROLE, put(change_device_role))
}
