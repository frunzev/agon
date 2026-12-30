use std::sync::Arc;

use agon_shared::answering::ServerError;
use agon_shared::encryption::RequestReceiver;
use axum::http::StatusCode;
use axum::middleware::from_fn_with_state;
use axum::routing::get;
use axum::{Extension, Router};

use super::app_server::SharedServer;
use crate::devices::refuse_on_backup;
use crate::devices::shared::HEALTH;
use crate::{agents, devices, projects, tasks, workflows, workspaces};

pub fn build_router(
    server: SharedServer,
    receiver: RequestReceiver,
) -> Router {
    Router::new()
        .route(HEALTH, get(report_health))
        .merge(devices::answer_requests(&server))
        .merge(workspaces::answer_requests())
        .merge(projects::answer_requests(&server))
        .merge(workflows::answer_requests(&server))
        .merge(agents::answer_requests(&server))
        .merge(tasks::answer_requests(&server))
        .fallback(report_unknown_route)
        .layer(from_fn_with_state(Arc::clone(&server), refuse_on_backup))
        .layer(Extension(receiver))
        .with_state(server)
}

async fn report_health() -> StatusCode {
    StatusCode::OK
}

async fn report_unknown_route() -> ServerError {
    ServerError::NotFound("the route")
}
