use axum::http::StatusCode;
use orchestration_api::work::{CreateApprovalRequest, DecideApprovalRequest};
use orchestration_core::approval::{
    ApprovalAction, ApprovalDecision, ApprovalRequest,
};
use orchestration_core::identifiers::WorkflowId;
use orchestration_core::scope::WorkspaceScope;
use orchestration_core::workflow::Workflow;
use orchestration_security::decisions::sign_decision;
use proptest::prelude::*;
use uuid::Uuid;

use crate::approval_decisions::{any_decision, decide_approval};
use crate::approval_tests::{decision_path, push_action, request_approval};
use crate::deletion_fixtures::{
    assert_deleted, create_workspace, read_last_audit_event, workspace_path,
};
use crate::fixtures::Account;
use crate::signature_check_fixtures::pair_signer;
use crate::test_client::{TestServer, block_on};
use crate::workflow_fixtures::{create_workflow, workflow_with_connections};

const APPROVAL_CASES: u32 = 6;
const NAME_PATTERN: &str = "[a-z][a-z0-9-]{0,20}";
const APPROVALS_PATH: &str = "/approvals";
const MOST_WORKFLOWS: usize = 3;

async fn list_approvals(
    test: &TestServer,
    account: &Account,
) -> Vec<ApprovalRequest> {
    test.get(&account.owner, APPROVALS_PATH).await.json()
}

fn audit_request_and_decision(
    action: ApprovalAction,
    decision: ApprovalDecision,
) -> (String, String) {
    let test = TestServer::start();
    block_on(async {
        let (account, _runner, approval) =
            request_approval(&test, action).await;
        let asked = read_last_audit_event(&test, &account).await;
        let status =
            decide_approval(&test, &account.owner, &approval, decision).await;
        assert_eq!(status, StatusCode::OK);
        let decided = read_last_audit_event(&test, &account).await;
        (asked, decided)
    })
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

        let (asked, decided) = audit_request_and_decision(action, decision);

        let verb = verb_of(decision);
        prop_assert_eq!(asked, format!("Asked to delete {what}"));
        prop_assert_eq!(decided, format!("{verb} deleting {what}"));
    }

    #[test]
    fn test_describe_decision_property_signings_are_named(
        workflow_bits in any::<u128>(),
        decision in any_decision(),
    ) {
        let action = ApprovalAction::SignWorkflow {
            workflow_id: WorkflowId(Uuid::from_u128(workflow_bits)),
        };

        let (asked, decided) = audit_request_and_decision(action, decision);

        let verb = verb_of(decision);
        prop_assert_eq!(asked, "Asked to sign a workflow");
        prop_assert_eq!(decided, format!("{verb} signing a workflow"));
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
            let request = DecideApprovalRequest { decision: signed };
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
            let (account, runner, kept) =
                request_approval(&test, push_action()).await;
            let doomed_id =
                create_workspace(&test, &account, &workspace_name).await;
            for _position in 0..workflow_count {
                let workflow = Workflow {
                    availability: WorkspaceScope::OnlyWorkspaces {
                        workspaces: vec![doomed_id],
                    },
                    ..workflow_with_connections(1, &[])
                };
                let created = create_workflow(&test, &account, workflow).await;
                let request = CreateApprovalRequest {
                    run_id: None,
                    action: ApprovalAction::SignWorkflow {
                        workflow_id: created.id,
                    },
                };
                let asked = test.post(&runner, APPROVALS_PATH, &request).await;
                assert_eq!(asked.status, StatusCode::CREATED);
            }
            let path = workspace_path(doomed_id);
            assert_deleted(&test.delete(&account.owner, &path).await);
            (kept, list_approvals(&test, &account).await)
        });

        prop_assert_eq!(approvals, vec![kept]);
    }
}
