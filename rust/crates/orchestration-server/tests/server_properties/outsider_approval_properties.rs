use axum::http::StatusCode;
use orchestration_core::approval::{
    ApprovalAction, ApprovalDecision, ApprovalRequest,
};
use proptest::prelude::*;

use crate::approval_decisions::{any_decision, decide_approval};
use crate::approval_tests::{
    pair_ready_runner, push_action, request_approval,
};
use crate::deletion_fixtures::create_workspace;
use crate::fixtures::Account;
use crate::helper_device::pair_helper;
use crate::runless_approval_tests::ask_without_a_run;
use crate::test_client::{TestServer, block_on};

const OUTSIDER_CASES: u32 = 6;
const NAME_PATTERN: &str = "[a-z][a-z0-9-]{0,20}";

async fn check_only_members_act(
    test: &TestServer,
    account: Account,
    approval: &ApprovalRequest,
    decision: ApprovalDecision,
) -> Result<(), TestCaseError> {
    let other_id = create_workspace(test, &account, "elsewhere").await;
    let elsewhere = Account {
        workspace_id: other_id,
        ..account
    };
    let outsider = pair_helper(test, &elsewhere).await.owner;
    let member = &elsewhere.owner;

    let seen_from_outside: Vec<ApprovalRequest> =
        test.get(&outsider, "/approvals").await.json();
    let outside_status =
        decide_approval(test, &outsider, approval, decision).await;
    let seen_by_member: Vec<ApprovalRequest> =
        test.get(member, "/approvals").await.json();
    let member_status =
        decide_approval(test, member, approval, decision).await;

    prop_assert_eq!(seen_from_outside, Vec::new());
    prop_assert_eq!(outside_status, StatusCode::FORBIDDEN);
    prop_assert_eq!(&seen_by_member, std::slice::from_ref(approval));
    prop_assert_eq!(member_status, StatusCode::OK);
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(OUTSIDER_CASES))]

    #[test]
    fn test_require_approval_access_property_a_run_belongs_to_its_workspace(
        decision in any_decision(),
    ) {
        let test = TestServer::start();
        block_on(async {
            let (account, _runner, approval) =
                request_approval(&test, push_action()).await;
            check_only_members_act(&test, account, &approval, decision).await
        })?;
    }

    #[test]
    fn test_require_approval_access_property_a_runner_asks_its_workspaces(
        target in NAME_PATTERN,
        decision in any_decision(),
    ) {
        let test = TestServer::start();
        block_on(async {
            let (account, runner) = pair_ready_runner(&test).await;
            let action = ApprovalAction::Deploy { target };
            let approval = ask_without_a_run(&test, &runner, action).await;
            check_only_members_act(&test, account, &approval, decision).await
        })?;
    }
}
