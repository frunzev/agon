use agon_shared::ids::WorkflowId;
use reqwest::Method;
use serde::Deserialize;
use serde_json::Value;

use crate::devices::{
    DeviceSession, Node, NodeError, SignedServerClient, encode_reply,
};
use crate::workflows::features::sign_workflow::{
    SignWorkflowRequest, WORKFLOW_SIGNATURE,
};
use crate::workflows::shared::{
    Workflow, fill_workflow_route, fingerprint_workflow, open_workflow,
    read_stored_workflow, render_workflow_document, show_workflow,
    sign_document, validate_workflow,
};

pub const SIGN_WORKFLOW_COMMAND_NAMES: [&str; 1] = ["sign_workflow"];

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub enum SignWorkflowCommand {
    SignWorkflow {
        workflow_id: WorkflowId,
        fingerprint: String,
    },
}

pub async fn handle_sign_workflow_command(
    node: &Node,
    command: SignWorkflowCommand,
) -> Result<Value, NodeError> {
    let SignWorkflowCommand::SignWorkflow {
        workflow_id,
        fingerprint,
    } = command;
    let session = node.open_session()?;
    let client = session.client();
    let stored = read_stored_workflow(&client, workflow_id).await?;
    if fingerprint_workflow(&stored.workflow) != fingerprint {
        return Err(NodeError::ChangedApproval);
    }
    send_workflow_signature(&session, &client, &stored.workflow).await?;
    encode_reply(&show_workflow(&session, &client, workflow_id).await?)
}

pub async fn send_workflow_signature(
    session: &DeviceSession,
    client: &SignedServerClient<'_>,
    sealed_workflow: &Workflow,
) -> Result<(), NodeError> {
    let opened_workflow = open_workflow(&session.keyring, sealed_workflow)?;
    validate_workflow(&opened_workflow)?;

    let sealed_document = render_workflow_document(sealed_workflow);
    let request = SignWorkflowRequest {
        signature: sign_document(&session.identity, &sealed_document),
    };
    let path = fill_workflow_route(WORKFLOW_SIGNATURE, sealed_workflow.id);
    client.submit(Method::POST, &path, &request).await
}
