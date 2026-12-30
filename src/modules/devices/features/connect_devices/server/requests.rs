use axum::Router;
use axum::routing::get;

use super::device_listing::list_devices;
use crate::devices::shared::{DEVICES, SharedServer};

pub fn answer_requests() -> Router<SharedServer> {
    Router::new().route(DEVICES, get(list_devices))
}
