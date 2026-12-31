use agon_modules::tasks::{
    APPROVALS, ApprovalAction, ApprovalDecision, ApprovalRequest,
    CreateApprovalRequest, DecideApprovalRequest, sign_decision,
};
use agon_shared::ids::WorkflowId;
use agon_shared::scope::WorkspaceScope;
use axum::http::StatusCode;
use proptest::prelude::*;
use uuid::Uuid;

use crate::support::server_properties::approval_decisions::{
    any_decision, decide_approval,
};
use crate::support::server_properties::approval_tests::{
    decision_path, pair_ready_runner, push_action, request_approval,
};
use crate::support::server_properties::deletion_fixtures::{
    assert_deleted, create_workspace, read_last_audit_event, workspace_path,
};
use crate::support::server_properties::fixtures::{Account, create_account};
use crate::support::server_properties::signature_check_fixtures::{
    ask_to_sign, pair_signer,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const APPROVAL_CASES: u32 = 6;
const NAME_PATTERN: &str = "[a-z][a-z0-9-]{0,20}";
const MOST_WORKFLOWS: usize = 3;

async fn list_approvals(
    test: &TestServer,
    account: &Account,
) -> Vec<ApprovalRequest> {
    test.get(&account.owner, APPROVALS).await.json()
}

async fn audit_decision(
    test: &TestServer,
    account: &Account,
    approval: &ApprovalRequest,
    decision: ApprovalDecision,
) -> String {
    let status =
        decide_approval(test, &account.owner, approval, decision).await;
    assert_eq!(status, StatusCode::OK);
    read_last_audit_event(test, account).await
}

fn verb_of(decision: ApprovalDecision) -> &'static str {
    match decision {
        ApprovalDecision::Approved => "Approved",
        ApprovalDecision::Denied => "Denied",
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(APPROVAL_CASES))]

    #[test]
    fn test_describe_decision_property_deletions_name_what_is_deleted(
        what in NAME_PATTERN,
        decision in any_decision(),
    ) {
        let action = ApprovalAction::DeleteBranchOrFiles {
            repository: "github.com/acme/app".to_owned(),
            what: what.clone(),
        };

        let test = TestServer::start();
        let (asked, decided) = block_on(async {
            let (account, _runner, approval) =
                request_approval(&test, action).await;
            let asked = read_last_audit_event(&test, &account).await;
            let decided =
                audit_decision(&test, &account, &approval, decision).await;
            (asked, decided)
        });

        let verb = verb_of(decision);
        let expected = format!("Asked for approval of deleting {what}");
        prop_assert_eq!(asked, expected);
        prop_assert_eq!(decided, format!("{verb} deleting {what}"));
    }

    #[test]
    fn test_describe_decision_property_signings_are_named(
        decision in any_decision(),
    ) {
        let test = TestServer::start();
        let decided = block_on(async {
            let account = create_account(&test).await;
            let everywhere = WorkspaceScope::AllWorkspaces;
            let approval = ask_to_sign(&test, &account, everywhere).await;
            audit_decision(&test, &account, &approval, decision).await
        });

        let verb = verb_of(decision);
        prop_assert_eq!(decided, format!("{verb} signing a workflow"));
    }

    #[test]
    fn test_create_approval_property_a_runner_asks_for_no_signature(
        workflow_bits in any::<u128>(),
    ) {
        let test = TestServer::start();
        let (response, approvals) = block_on(async {
            let (account, runner) = pair_ready_runner(&test).await;
            let request = CreateApprovalRequest {
                id: None,
                run_id: None,
                action: ApprovalAction::SignWorkflow {
                    workflow_id: WorkflowId(Uuid::from_u128(workflow_bits)),
                },
            };
            let response = test.post(&runner, APPROVALS, &request).await;
            (response, list_approvals(&test, &account).await)
        });

        prop_assert_eq!(response.status, StatusCode::FORBIDDEN);
        prop_assert_eq!(
            response.error_message(),
            "only a change of a workflow asks for its signature"
        );
        prop_assert_eq!(approvals, Vec::new());
    }

    #[test]
    fn test_decide_approval_property_nobody_sends_anothers_decision(
        decision in any_decision(),
        is_owner_sending in any::<bool>(),
    ) {
        let test = TestServer::start();
        let (response, approvals) = block_on(async {
            let (account, _runner, approval) =
                request_approval(&test, push_action()).await;
            let other = pair_signer(&test, &account).await.identity;
            let (sender, signer) = if is_owner_sending {
                (&account.owner, &other)
            } else {
                (&other, &account.owner)
            };
            let signed =
                sign_decision(signer, &approval, decision, test.now())
                    .expect("the decision signs");
            let request = DecideApprovalRequest {
                decision: signed,
                instructions_proof: None,
            };
            let path = decision_path(&approval);
            let response = test.post(sender, &path, &request).await;
            (response, list_approvals(&test, &account).await)
        });

        prop_assert_eq!(response.status, StatusCode::FORBIDDEN);
        prop_assert_eq!(
            response.error_message(),
            "a device can only send its own decision"
        );
        prop_assert_eq!(&approvals[0].decision, &None);
    }

    #[test]
    fn test_delete_workspace_property_drops_only_its_signing_requests(
        workflow_count in 1..=MOST_WORKFLOWS,
        workspace_name in NAME_PATTERN,
    ) {
        let test = TestServer::start();
        let (kept, approvals) = block_on(async {
            let (account, _runner, kept) =
                request_approval(&test, push_action()).await;
            let doomed_id =
                create_workspace(&test, &account, &workspace_name).await;
            for _position in 0..workflow_count {
                let only_doomed = WorkspaceScope::OnlyWorkspaces {
                    workspaces: vec![doomed_id],
                };
                ask_to_sign(&test, &account, only_doomed).await;
            }
            let path = workspace_path(doomed_id);
            assert_deleted(&test.delete(&account.owner, &path).await);
            (kept, list_approvals(&test, &account).await)
        });

        prop_assert_eq!(approvals, vec![kept]);
    }
}
