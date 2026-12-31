use agon_modules::tasks::ChangeWorkspaceApprovalPolicyRequest;
use agon_modules::workspaces::Workspace;
use agon_shared::ids::WorkspaceId;
use agon_shared::policies::ApprovalPolicy;
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::support::server_properties::claim_fixtures::{
    claim_workspace_task, create_account_with_runner,
};
use crate::support::server_properties::fixtures::{
    Account, create_account, identity_from_seed, read_workspace,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const WORKSPACE_APPROVAL_CASES: u32 = 6;
const RUNNER_SLOTS: u32 = 2;
const STRANGER_SEED: u8 = 91;

fn approval_policy() -> impl Strategy<Value = ApprovalPolicy> {
    prop_oneof![
        Just(ApprovalPolicy::AskBeforeRiskyActions),
        Just(ApprovalPolicy::NeverAsk),
    ]
}

fn approval_policy_path(workspace_id: WorkspaceId) -> String {
    format!("/workspaces/{}/approval-policy", workspace_id.0)
}

async fn change_policy(
    test: &TestServer,
    account: &Account,
    approval_policy: ApprovalPolicy,
) -> Workspace {
    let request = ChangeWorkspaceApprovalPolicyRequest {
        approval_policy,
        proof: None,
    };
    let path = approval_policy_path(account.workspace_id);
    let response = test.put(&account.owner, &path, &request).await;
    assert_eq!(response.status, StatusCode::OK, "{response:?}");
    response.json()
}

#[test]
fn test_create_account_starts_the_workspace_on_auto() {
    let test = TestServer::start();

    let workspace = block_on(async {
        let account = create_account(&test).await;
        read_workspace(&test, &account).await
    });

    assert_eq!(workspace.approval_policy, ApprovalPolicy::NeverAsk);
}

#[test]
fn test_change_workspace_approval_policy_refuses_outsiders() {
    let test = TestServer::start();
    let stranger = identity_from_seed(STRANGER_SEED);

    let status = block_on(async {
        let account = create_account(&test).await;
        let request = ChangeWorkspaceApprovalPolicyRequest {
            approval_policy: ApprovalPolicy::AskBeforeRiskyActions,
            proof: None,
        };
        let path = approval_policy_path(account.workspace_id);
        test.put(&stranger, &path, &request).await.status
    });

    assert!(status.is_client_error(), "{status}");
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(WORKSPACE_APPROVAL_CASES))]

    #[test]
    fn test_change_workspace_approval_policy_property_the_choice_is_kept(
        approval_policy in approval_policy(),
    ) {
        let test = TestServer::start();

        let (answered, listed) = block_on(async {
            let account = create_account(&test).await;
            let answered = change_policy(&test, &account, approval_policy)
                .await;
            let listed = read_workspace(&test, &account).await;
            (answered, listed)
        });

        prop_assert_eq!(answered.approval_policy, approval_policy);
        prop_assert_eq!(listed.approval_policy, approval_policy);
    }

    #[test]
    fn test_claim_next_run_property_carries_the_workspace_approval_policy(
        approval_policy in approval_policy(),
    ) {
        let test = TestServer::start();

        let assignment = block_on(async {
            let (account, runner) =
                create_account_with_runner(&test, RUNNER_SLOTS).await;
            change_policy(&test, &account, approval_policy).await;
            claim_workspace_task(&test, &account, &runner).await
        });

        prop_assert_eq!(assignment.workspace_approval_policy, approval_policy);
    }
}
