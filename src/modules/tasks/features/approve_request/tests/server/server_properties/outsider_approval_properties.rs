use agon_modules::tasks::{ApprovalAction, ApprovalDecision, ApprovalRequest};
use agon_shared::encryption::DeviceIdentity;
use agon_shared::scope::WorkspaceScope;
use axum::http::StatusCode;
use proptest::prelude::*;

use super::runless_approval_tests::ask_without_a_run;
use crate::support::server_properties::approval_decisions::{
    any_decision, decide_approval,
};
use crate::support::server_properties::approval_tests::{
    pair_ready_runner, push_action, request_approval,
};
use crate::support::server_properties::deletion_fixtures::create_workspace;
use crate::support::server_properties::device_place_fixtures::remove_from_workspace;
use crate::support::server_properties::fixtures::{Account, create_account};
use crate::support::server_properties::helper_device::pair_helper;
use crate::support::server_properties::signature_check_fixtures::ask_to_sign;
use crate::support::server_properties::test_client::{TestServer, block_on};

const OUTSIDER_CASES: u32 = 6;
const NAME_PATTERN: &str = "[a-z][a-z0-9-]{0,20}";

async fn list_seen_by(
    test: &TestServer,
    device: &DeviceIdentity,
) -> Vec<ApprovalRequest> {
    test.get(device, "/approvals").await.json()
}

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

    let seen_from_outside = list_seen_by(test, &outsider).await;
    let outside_status =
        decide_approval(test, &outsider, approval, decision).await;
    let seen_by_member = list_seen_by(test, member).await;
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

    #[test]
    fn test_require_approval_access_property_a_signing_asks_who_may_sign(
        is_for_one_workspace in any::<bool>(),
        decision in any_decision(),
    ) {
        let test = TestServer::start();
        block_on(async {
            let account = create_account(&test).await;
            let availability = if is_for_one_workspace {
                WorkspaceScope::OnlyWorkspaces {
                    workspaces: vec![account.workspace_id],
                }
            } else {
                WorkspaceScope::AllWorkspaces
            };
            let approval = ask_to_sign(&test, &account, availability).await;
            check_only_members_act(&test, account, &approval, decision).await
        })?;
    }

    #[test]
    fn test_require_approval_access_property_a_signing_outlives_its_asker(
        decision in any_decision(),
    ) {
        let test = TestServer::start();
        let (approval, seen, status) = block_on(async {
            let account = create_account(&test).await;
            let colleague = pair_helper(&test, &account).await;
            let everywhere = WorkspaceScope::AllWorkspaces;
            let approval = ask_to_sign(&test, &account, everywhere).await;
            let asker_id = account.owner.device_id();
            let acme_id = account.workspace_id;
            let removed =
                remove_from_workspace(&test, &colleague, acme_id, &asker_id)
                    .await;
            assert_eq!(removed, StatusCode::NO_CONTENT);
            let seen = list_seen_by(&test, &colleague.owner).await;
            let status =
                decide_approval(&test, &colleague.owner, &approval, decision)
                    .await;
            (approval, seen, status)
        });

        prop_assert_eq!(seen, vec![approval]);
        prop_assert_eq!(status, StatusCode::OK);
    }
}
