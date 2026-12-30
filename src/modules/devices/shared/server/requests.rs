use axum::Router;
use axum::routing::{get, put};

use super::app_server::SharedServer;
use super::audit_log::show_audit_log;
use super::earlier_names::{list_earlier_names, seal_earlier_names};
use super::events::poll_events;
use super::peer_addresses::publish_peer_address;
use crate::devices::shared::{
    AUDIT, DEVICE_PEER_ADDRESS, EARLIER_NAMES, EVENTS,
};

pub fn answer_device_requests() -> Router<SharedServer> {
    Router::new()
        .route(DEVICE_PEER_ADDRESS, put(publish_peer_address))
        .route(AUDIT, get(show_audit_log))
        .route(EVENTS, get(poll_events))
}

pub fn answer_earlier_name_requests() -> Router<SharedServer> {
    Router::new().route(
        EARLIER_NAMES,
        get(list_earlier_names).put(seal_earlier_names),
    )
}
