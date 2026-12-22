use axum::http::StatusCode;
use orchestration_core::approval::{ApprovalDecision, ApprovalRequest};

use crate::finished_run_properties::approval_ending_support::{
    choose_decision, decide_approval, find_listed, list_approvals,
};
use crate::run_fixtures::ClaimedRun;
use crate::test_client::TestServer;

pub struct DecisionAttempt {
    pub status: StatusCode,
    pub stored: Option<ApprovalRequest>,
}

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

pub async fn decide_then_read_from_runner(
    test: &TestServer,
    claimed: &ClaimedRun,
    approval: &ApprovalRequest,
    is_approved: bool,
) -> DecisionAttempt {
    let status = decide_as_owner(test, claimed, approval, is_approved).await;
    let to_runner = list_approvals(test, &claimed.holder).await;
    let stored = find_listed(&to_runner, approval).cloned();
    DecisionAttempt { status, stored }
}

pub fn read_signed_decision(
    listed: Option<&ApprovalRequest>,
) -> Option<ApprovalDecision> {
    let signed = listed.and_then(|approval| approval.decision.as_ref());
    signed.map(|signed_decision| signed_decision.decision)
}
