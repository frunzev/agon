use std::fs;

use axum::http::StatusCode;
use orchestration_api::accounts::{RevokeDeviceRequest, revocation_statement};
use orchestration_api::catalog::{
    SaveWorkflowRequest, SignWorkflowRequest, WorkflowListing,
};
use orchestration_api::routes::{DEVICES, TASKS, WORKFLOWS};
use orchestration_api::work::TaskStart;
use orchestration_core::device::{Device, DeviceRole, RunnerTarget};
use orchestration_core::identifiers::WorkflowId;
use orchestration_core::workflow::{Workflow, WorkflowAgent};
use orchestration_core::workflow_document::render_workflow_document;
use orchestration_security::documents::sign_document;
use orchestration_security::identity::DeviceIdentity;
use serde_json::Value;

use crate::fixtures::{
    Account, create_project, identity_from_seed, pair_device, save_task,
};
use crate::test_client::{TestResponse, TestServer};
use crate::workflow_fixtures::{
    create_workflow, release_workflow, workflow_agent, workflow_task,
};

const FIRST_STEP_NAME: &str = "plan";
const SECOND_STEP_NAME: &str = "build-ios";
pub const STEP_NAME_PATTERN: &str = "[a-z][a-z0-9-]{0,20}";
const SIGNER_SEED: u8 = 71;
const SIGNER_NAME: &str = "mac-mini";
const STATE_FILE_NAME: &str = "state.json";
const LEGACY_DOCUMENT_LINE: &str = "legacy_format: true\n";
const SIGNATURE_PATH_END: &str = "/signature";
const DISCARD_PATH_END: &str = "/discard";
const REVOKE_PATH_END: &str = "/revoke";
const RUNS_PATH_END: &str = "/runs";
const RENAMED_STEP_INDEX: usize = 1;

pub struct SignerDevice {
    pub identity: DeviceIdentity,
    pub device: Device,
}

pub fn is_new_step_name(step_name: &str) -> bool {
    step_name != FIRST_STEP_NAME && step_name != SECOND_STEP_NAME
}

pub fn workflow_path(workflow_id: WorkflowId) -> String {
    format!("{WORKFLOWS}/{}", workflow_id.0)
}

pub async fn create_sample_workflow(
    test: &TestServer,
    account: &Account,
) -> Workflow {
    let sample = release_workflow(
        workflow_agent(FIRST_STEP_NAME, RunnerTarget::AnyFreeRunner),
        workflow_agent(SECOND_STEP_NAME, RunnerTarget::AnyFreeRunner),
    );
    create_workflow(test, account, sample).await
}

pub async fn sign_as(
    test: &TestServer,
    signer: &DeviceIdentity,
    workflow: &Workflow,
) -> Workflow {
    let document = render_workflow_document(workflow);
    let request = SignWorkflowRequest {
        signature: sign_document(signer, &document),
    };
    let path = format!("{}{SIGNATURE_PATH_END}", workflow_path(workflow.id));
    let response = test.post(signer, &path, &request).await;
    assert_eq!(response.status, StatusCode::OK, "{response:?}");
    response.json()
}

pub async fn pair_signer(
    test: &TestServer,
    account: &Account,
) -> SignerDevice {
    let identity = identity_from_seed(SIGNER_SEED);
    let device =
        pair_device(test, account, &identity, SIGNER_NAME, DeviceRole::Client)
            .await;
    SignerDevice { identity, device }
}

async fn revoke(test: &TestServer, account: &Account, device: &Device) {
    let request = RevokeDeviceRequest {
        approval_signature: account
            .owner
            .sign(&revocation_statement(&device.id)),
    };
    let path = format!("{DEVICES}/{}{REVOKE_PATH_END}", device.id.0);
    let response = test.post(&account.owner, &path, &request).await;
    assert_eq!(response.status, StatusCode::OK, "{response:?}");
}

pub async fn sign_on_revoked_device(
    test: &TestServer,
    account: &Account,
) -> Workflow {
    let created = create_sample_workflow(test, account).await;
    let signing_device = pair_signer(test, account).await;
    let signed = sign_as(test, &signing_device.identity, &created).await;
    revoke(test, account, &signing_device.device).await;
    signed
}

pub async fn rename_second_step(
    test: &TestServer,
    account: &Account,
    workflow: &Workflow,
    step_name: &str,
) -> Workflow {
    let renamed_step = WorkflowAgent {
        name: step_name.to_owned(),
        ..workflow.agents[RENAMED_STEP_INDEX].clone()
    };
    let mut edited = workflow.clone();
    edited.agents[RENAMED_STEP_INDEX] = renamed_step;
    let request = SaveWorkflowRequest { workflow: edited };
    let path = workflow_path(workflow.id);
    let response = test.put(&account.owner, &path, &request).await;
    assert_eq!(response.status, StatusCode::OK, "{response:?}");
    response.json()
}

pub async fn discard_change(
    test: &TestServer,
    account: &Account,
    workflow_id: WorkflowId,
) -> TestResponse {
    let path = format!("{}{DISCARD_PATH_END}", workflow_path(workflow_id));
    test.post_empty(&account.owner, &path).await
}

pub async fn read_listing(
    test: &TestServer,
    account: &Account,
    workflow_id: WorkflowId,
) -> WorkflowListing {
    let listings: Vec<WorkflowListing> =
        test.get(&account.owner, WORKFLOWS).await.json();
    listings
        .into_iter()
        .find(|listing| listing.workflow.id == workflow_id)
        .expect("the workflow is listed")
}

pub async fn plan_workflow_task(
    test: &TestServer,
    account: &Account,
    workflow_id: WorkflowId,
) -> String {
    let project = create_project(test, account).await;
    let task = workflow_task(project.id, workflow_id);
    let saved = save_task(test, account, task, TaskStart::Later).await;
    format!("{TASKS}/{}{RUNS_PATH_END}", saved.task.id.0)
}

pub async fn start_run(
    test: &TestServer,
    account: &Account,
    runs_path: &str,
) -> StatusCode {
    test.post_empty(&account.owner, runs_path).await.status
}

pub fn sign_in_legacy_format(
    test: &TestServer,
    signer: &DeviceIdentity,
    workflow: &Workflow,
) -> TestServer {
    let current_document = render_workflow_document(workflow);
    let legacy_document = format!("{current_document}{LEGACY_DOCUMENT_LINE}");
    let legacy_signature =
        serde_json::to_value(sign_document(signer, &legacy_document))
            .expect("a signature encodes");

    let state_path = test.directory.path().join(STATE_FILE_NAME);
    let saved_text = fs::read_to_string(&state_path).expect("state is saved");
    let mut saved_state: Value =
        serde_json::from_str(&saved_text).expect("state decodes");
    let record = &mut saved_state["workflows"][workflow.id.0.to_string()];
    record["current"]["signature"] = legacy_signature.clone();
    record["last_signed"]["signature"] = legacy_signature;
    let changed_text =
        serde_json::to_string(&saved_state).expect("state encodes");
    fs::write(&state_path, changed_text).expect("state is writable");
    test.restart()
}
