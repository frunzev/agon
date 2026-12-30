use axum::Router;
use axum::routing::{get, post};

use super::approvals::{create_approval, decide_approval, list_approvals};
use crate::devices::SharedServer;
use crate::tasks::shared::{APPROVAL_DECISION, APPROVALS};

pub fn answer_requests() -> Router<SharedServer> {
    Router::new()
        .route(APPROVALS, get(list_approvals).post(create_approval))
        .route(APPROVAL_DECISION, post(decide_approval))
}
