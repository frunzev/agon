use axum::Router;
use axum::routing::post;

use super::workflow_signing::sign_workflow;
use crate::devices::SharedServer;
use crate::workflows::features::sign_workflow::WORKFLOW_SIGNATURE;

pub fn answer_requests() -> Router<SharedServer> {
    Router::new().route(WORKFLOW_SIGNATURE, post(sign_workflow))
}
