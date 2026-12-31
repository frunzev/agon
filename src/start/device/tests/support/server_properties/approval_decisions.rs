use agon_modules::tasks::{
    ApprovalDecision, ApprovalRequest, DecideApprovalRequest, sign_decision,
};
use agon_shared::encryption::DeviceIdentity;
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::support::server_properties::test_client::{
    TestResponse, TestServer,
};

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
    let request = DecideApprovalRequest {
        decision: signed,
        instructions_proof: None,
    };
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
