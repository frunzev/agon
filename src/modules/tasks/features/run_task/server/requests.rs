use axum::Router;
use axum::routing::{get, post, put};

use super::attached_files::{save_attached_file, show_attached_file};
use super::claims::claim_next_run;
use super::run_events::post_run_events;
use super::runners::{list_runners, receive_heartbeat, set_accepting_runs};
use super::workspace_approvals::change_workspace_approval_policy;
use crate::devices::SharedServer;
use crate::tasks::shared::{
    RUN_EVENTS, RUNNER_ACCEPTING, RUNNER_CLAIM, RUNNER_HEARTBEAT, RUNNERS,
    WORKSPACE_APPROVAL_POLICY, WORKSPACE_ATTACHED_FILE,
};

pub fn answer_requests() -> Router<SharedServer> {
    Router::new()
        .route(
            WORKSPACE_ATTACHED_FILE,
            put(save_attached_file).get(show_attached_file),
        )
        .route(RUN_EVENTS, post(post_run_events))
        .route(RUNNERS, get(list_runners))
        .route(RUNNER_HEARTBEAT, post(receive_heartbeat))
        .route(RUNNER_CLAIM, post(claim_next_run))
        .route(RUNNER_ACCEPTING, put(set_accepting_runs))
}

pub fn answer_policy_requests() -> Router<SharedServer> {
    Router::new().route(
        WORKSPACE_APPROVAL_POLICY,
        put(change_workspace_approval_policy),
    )
}
