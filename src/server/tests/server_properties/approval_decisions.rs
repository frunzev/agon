use axum::http::StatusCode;
use orchestration_api::work::DecideApprovalRequest;
use orchestration_core::approval::{ApprovalDecision, ApprovalRequest};
use orchestration_security::decisions::sign_decision;
use orchestration_security::identity::DeviceIdentity;
use proptest::prelude::*;

use crate::test_client::{TestResponse, TestServer};

pub fn any_decision() -> impl Strategy<Value = ApprovalDecision> {
    prop_oneof![
        Just(ApprovalDecision::Approved),
        Just(ApprovalDecision::Denied),
    ]
}

pub async fn send_decision(
    test: &TestServer,
    owner: &DeviceIdentity,
    approval: &ApprovalRequest,
    decision: ApprovalDecision,
) -> TestResponse {
    let signed = sign_decision(owner, approval, decision, test.now())
        .expect("the decision signs");
    let request = DecideApprovalRequest { decision: signed };
    let path = format!("/approvals/{}/decision", approval.id.0);
    test.post(owner, &path, &request).await
}

pub async fn decide_approval(
    test: &TestServer,
    owner: &DeviceIdentity,
    approval: &ApprovalRequest,
    decision: ApprovalDecision,
) -> StatusCode {
    send_decision(test, owner, approval, decision).await.status
}
