use axum::Router;
use axum::routing::post;

use super::device_revocation::revoke_device;
use crate::devices::shared::{DEVICE_REVOKE, SharedServer};

pub fn answer_requests() -> Router<SharedServer> {
    Router::new().route(DEVICE_REVOKE, post(revoke_device))
}
