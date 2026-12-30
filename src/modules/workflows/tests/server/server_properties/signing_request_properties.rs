use agon_modules::tasks::{APPROVALS, ApprovalAction, ApprovalRequest};
use agon_modules::workflows::Workflow;
use agon_shared::ids::WorkflowId;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::support::server_properties::deletion_fixtures::{
    assert_deleted, read_last_audit_event,
};
use crate::support::server_properties::fixtures::{Account, create_account};
use crate::support::server_properties::signature_check_fixtures::{
    STEP_NAME_PATTERN, create_sample_workflow, discard_change,
    is_new_step_name, rename_second_step, sign_as, workflow_path,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const SIGNING_CASES: u32 = 6;
const MOST_CHANGES: usize = 5;
const MOST_WORKFLOWS: usize = 4;
const UNSIGNED_STEP_NAME: &str = "check";

async fn list_signing_requests(
    test: &TestServer,
    account: &Account,
) -> Vec<WorkflowId> {
    let approvals: Vec<ApprovalRequest> =
        test.get(&account.owner, APPROVALS).await.json();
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
    fn test_drop_signing_requests_property_a_deletion_ends_only_its_own(
        workflow_count in 1..=MOST_WORKFLOWS,
        deleted_position in any::<Index>(),
    ) {
        let test = TestServer::start();
        let (mut waiting_ids, mut asked, event) = block_on(async {
            let account = create_account(&test).await;
            let mut waiting_ids = Vec::new();
            for _position in 0..workflow_count {
                let signed = create_signed_sample(&test, &account).await;
                let new_name = UNSIGNED_STEP_NAME;
                rename_second_step(&test, &account, &signed, new_name).await;
                waiting_ids.push(signed.id);
            }
            let deleted = deleted_position.index(workflow_count);
            let path = workflow_path(waiting_ids.remove(deleted));
            assert_deleted(&test.delete(&account.owner, &path).await);
            let event = read_last_audit_event(&test, &account).await;
            let asked = list_signing_requests(&test, &account).await;
            (waiting_ids, asked, event)
        });

        waiting_ids.sort();
        asked.sort();
        prop_assert_eq!(asked, waiting_ids);
        prop_assert_eq!(event, "Deleted workflow release");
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
