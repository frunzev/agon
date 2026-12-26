use axum::http::StatusCode;
use orchestration_api::catalog::{
    SaveWorkflowRequest, SignWorkflowRequest, WorkflowListing,
};
use orchestration_api::routes::{TASKS, WORKFLOWS};
use orchestration_api::work::{SaveTaskRequest, TaskStart};
use orchestration_core::identifiers::WorkflowId;
use orchestration_core::scope::WorkspaceScope;
use orchestration_core::workflow::Workflow;
use orchestration_core::workflow_document::render_workflow_document;
use orchestration_security::documents::sign_document;
use proptest::prelude::*;
use uuid::Uuid;

use crate::deletion_fixtures::{create_workspace, list_task_ids};
use crate::fixtures::{Account, create_account, create_project};
use crate::signature_check_fixtures::{
    create_sample_workflow, pair_signer, workflow_path,
};
use crate::test_client::{TestResponse, TestServer, block_on};
use crate::workflow_fixtures::{
    create_workflow, workflow_task, workflow_with_connections,
};

const REFUSAL_CASES: u32 = 6;
const NAME_PATTERN: &str = "[a-z][a-z0-9-]{0,20}";
const MOST_STEPS: usize = 4;

async fn list_workflows(
    test: &TestServer,
    account: &Account,
) -> Vec<Workflow> {
    let listings: Vec<WorkflowListing> =
        test.get(&account.owner, WORKFLOWS).await.json();
    listings
        .into_iter()
        .map(|listing| listing.workflow)
        .collect()
}

fn check_refused_change_keeps_workflow<SendChange>(
    expected_status: StatusCode,
    send_change: SendChange,
) -> Result<(), TestCaseError>
where
    SendChange: AsyncFnOnce(&TestServer, &Account, &Workflow) -> TestResponse,
{
    let test = TestServer::start();
    let (status, stored, listed) = block_on(async {
        let account = create_account(&test).await;
        let stored = create_sample_workflow(&test, &account).await;
        let response = send_change(&test, &account, &stored).await;
        let listed = list_workflows(&test, &account).await;
        (response.status, stored, listed)
    });

    prop_assert_eq!(status, expected_status);
    prop_assert_eq!(listed, vec![stored]);
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REFUSAL_CASES))]

    #[test]
    fn test_create_workflow_property_a_taken_id_keeps_its_workflow(
        name in NAME_PATTERN,
    ) {
        let repeat_id = async |test: &TestServer,
                               account: &Account,
                               stored: &Workflow| {
            let workflow = Workflow {
                name,
                ..stored.clone()
            };
            let request = SaveWorkflowRequest { workflow };
            test.post(&account.owner, WORKFLOWS, &request).await
        };

        check_refused_change_keeps_workflow(StatusCode::CONFLICT, repeat_id)?;
    }

    #[test]
    fn test_update_workflow_property_another_id_changes_nothing(
        name in NAME_PATTERN,
        other_id_bits in any::<u128>(),
    ) {
        let change_id = async |test: &TestServer,
                               account: &Account,
                               stored: &Workflow| {
            let workflow = Workflow {
                id: WorkflowId(Uuid::from_u128(other_id_bits)),
                name,
                ..stored.clone()
            };
            let request = SaveWorkflowRequest { workflow };
            let path = workflow_path(stored.id);
            test.put(&account.owner, &path, &request).await
        };

        check_refused_change_keeps_workflow(
            StatusCode::UNPROCESSABLE_ENTITY,
            change_id,
        )?;
    }

    #[test]
    fn test_sign_workflow_property_nobody_sends_anothers_signature(
        step_count in 1..=MOST_STEPS,
        is_owner_sending in any::<bool>(),
    ) {
        let test = TestServer::start();
        let (response, listed) = block_on(async {
            let account = create_account(&test).await;
            let other = pair_signer(&test, &account).await.identity;
            let workflow = workflow_with_connections(step_count, &[]);
            let created = create_workflow(&test, &account, workflow).await;
            let (sender, signer) = if is_owner_sending {
                (&account.owner, &other)
            } else {
                (&other, &account.owner)
            };
            let document = render_workflow_document(&created);
            let request = SignWorkflowRequest {
                signature: sign_document(signer, &document),
            };
            let path = format!("{}/signature", workflow_path(created.id));
            let response = test.post(sender, &path, &request).await;
            (response, list_workflows(&test, &account).await)
        });

        prop_assert_eq!(response.status, StatusCode::FORBIDDEN);
        prop_assert_eq!(
            response.error_message(),
            "a device can only send its own signature"
        );
        prop_assert_eq!(&listed[0].signature, &None);
    }

    #[test]
    fn test_save_task_property_a_workflow_of_other_workspaces_is_refused(
        workspace_name in NAME_PATTERN,
        step_count in 1..=MOST_STEPS,
    ) {
        let test = TestServer::start();
        let (response, task_ids) = block_on(async {
            let account = create_account(&test).await;
            let project = create_project(&test, &account).await;
            let other_id =
                create_workspace(&test, &account, &workspace_name).await;
            let workflow = Workflow {
                availability: WorkspaceScope::OnlyWorkspaces {
                    workspaces: vec![other_id],
                },
                ..workflow_with_connections(step_count, &[])
            };
            let created = create_workflow(&test, &account, workflow).await;
            let request = SaveTaskRequest {
                task: workflow_task(project.id, created.id),
                start: TaskStart::Later,
            };
            let response = test.post(&account.owner, TASKS, &request).await;
            (response, list_task_ids(&test, &account).await)
        });

        prop_assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
        prop_assert_eq!(
            response.error_message(),
            "workflow generated is not available in this workspace"
        );
        prop_assert_eq!(task_ids, Vec::new());
    }
}
