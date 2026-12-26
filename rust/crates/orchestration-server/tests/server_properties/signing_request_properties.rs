use orchestration_core::approval::{ApprovalAction, ApprovalRequest};
use orchestration_core::identifiers::WorkflowId;
use orchestration_core::workflow::Workflow;
use proptest::prelude::*;

use crate::fixtures::{Account, create_account};
use crate::signature_check_fixtures::{
    STEP_NAME_PATTERN, create_sample_workflow, discard_change,
    is_new_step_name, rename_second_step, sign_as,
};
use crate::test_client::{TestServer, block_on};

const APPROVALS_PATH: &str = "/approvals";
const SIGNING_CASES: u32 = 6;
const MOST_CHANGES: usize = 5;

async fn list_signing_requests(
    test: &TestServer,
    account: &Account,
) -> Vec<WorkflowId> {
    let approvals: Vec<ApprovalRequest> =
        test.get(&account.owner, APPROVALS_PATH).await.json();
    let mut workflow_ids = Vec::new();
    for approval in approvals {
        if let ApprovalAction::SignWorkflow { workflow_id } = approval.action {
            workflow_ids.push(workflow_id);
        }
    }
    workflow_ids
}

async fn create_signed_sample(
    test: &TestServer,
    account: &Account,
) -> Workflow {
    let created = create_sample_workflow(test, account).await;
    sign_as(test, &account.owner, &created).await
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SIGNING_CASES))]

    #[test]
    fn test_refresh_signing_request_property_asks_once_until_discarded(
        step_names in prop::collection::vec(
            STEP_NAME_PATTERN,
            1..=MOST_CHANGES,
        ),
    ) {
        let are_new = step_names.iter().all(|name| is_new_step_name(name));
        prop_assume!(are_new);
        let test = TestServer::start();
        let (signed_id, asked, asked_after_discard) = block_on(async {
            let account = create_account(&test).await;
            let signed = create_signed_sample(&test, &account).await;
            for step_name in &step_names {
                rename_second_step(&test, &account, &signed, step_name).await;
            }
            let asked = list_signing_requests(&test, &account).await;
            discard_change(&test, &account, signed.id).await;
            let after = list_signing_requests(&test, &account).await;
            (signed.id, asked, after)
        });

        prop_assert_eq!(asked, vec![signed_id]);
        prop_assert_eq!(asked_after_discard, Vec::new());
    }

    #[test]
    fn test_drop_signing_requests_property_signing_ends_the_request(
        step_name in STEP_NAME_PATTERN,
    ) {
        prop_assume!(is_new_step_name(&step_name));
        let test = TestServer::start();
        let asked = block_on(async {
            let account = create_account(&test).await;
            let signed = create_signed_sample(&test, &account).await;
            let changed =
                rename_second_step(&test, &account, &signed, &step_name).await;
            sign_as(&test, &account.owner, &changed).await;
            list_signing_requests(&test, &account).await
        });

        prop_assert_eq!(asked, Vec::new());
    }

    #[test]
    fn test_asks_to_sign_property_only_the_signed_workflow_is_answered(
        step_name in STEP_NAME_PATTERN,
    ) {
        prop_assume!(is_new_step_name(&step_name));
        let test = TestServer::start();
        let (waiting_id, asked) = block_on(async {
            let account = create_account(&test).await;
            let first = create_signed_sample(&test, &account).await;
            let second = create_signed_sample(&test, &account).await;
            let changed =
                rename_second_step(&test, &account, &first, &step_name).await;
            rename_second_step(&test, &account, &second, &step_name).await;
            sign_as(&test, &account.owner, &changed).await;
            let asked = list_signing_requests(&test, &account).await;
            (second.id, asked)
        });

        prop_assert_eq!(asked, vec![waiting_id]);
    }

    #[test]
    fn test_waits_for_new_signature_property_a_new_workflow_never_asks(
        step_name in STEP_NAME_PATTERN,
    ) {
        prop_assume!(is_new_step_name(&step_name));
        let test = TestServer::start();
        let asked = block_on(async {
            let account = create_account(&test).await;
            let created = create_sample_workflow(&test, &account).await;
            rename_second_step(&test, &account, &created, &step_name).await;
            list_signing_requests(&test, &account).await
        });

        prop_assert_eq!(asked, Vec::new());
    }
}
