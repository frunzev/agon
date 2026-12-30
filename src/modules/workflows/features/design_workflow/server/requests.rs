use axum::Router;
use axum::routing::{get, post, put};

use super::workflow_deletion::delete_workflow;
use super::workflow_listings::list_workflows;
use super::workflows::{
    create_workflow, discard_workflow_change, update_workflow,
};
use crate::devices::SharedServer;
use crate::workflows::features::design_workflow::{
    WORKFLOW, WORKFLOW_DISCARD,
};
use crate::workflows::shared::WORKFLOWS;

pub fn answer_requests() -> Router<SharedServer> {
    Router::new()
        .route(WORKFLOWS, get(list_workflows).post(create_workflow))
        .route(WORKFLOW, put(update_workflow).delete(delete_workflow))
        .route(WORKFLOW_DISCARD, post(discard_workflow_change))
}
