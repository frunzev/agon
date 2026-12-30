use agon_modules::tasks::{ApprovalDecision, ApprovalRequest};
use axum::http::StatusCode;

use crate::approve_request::server::finished_run_properties::approval_ending_support::choose_decision;
use crate::support::server_properties::approval_decisions::decide_approval;
use crate::support::server_properties::run_fixtures::ClaimedRun;
use crate::support::server_properties::test_client::TestServer;

pub async fn decide_as_owner(
    test: &TestServer,
    claimed: &ClaimedRun,
    approval: &ApprovalRequest,
    is_approved: bool,
) -> StatusCode {
    let owner = &claimed.account.owner;
    let decision = choose_decision(is_approved);
    decide_approval(test, owner, approval, decision).await
}

pub fn read_signed_decision(
    listed: Option<&ApprovalRequest>,
) -> Option<ApprovalDecision> {
    let signed = listed.and_then(|approval| approval.decision.as_ref());
    signed.map(|signed_decision| signed_decision.decision)
}
