use agon_shared::answering::ServerError;
use agon_shared::ids::WorkflowId;

use crate::devices::{StoredState, WorkflowRecord, signing_key_of};
use crate::workflows::shared::{
    SignatureState, Workflow, render_workflow_document, signature_state,
};

pub const UNKNOWN_WORKFLOW: &str = "the workflow";

#[must_use]
pub fn read_signature_state(
    state: &StoredState,
    workflow: &Workflow,
) -> SignatureState {
    let signature = workflow.signature.as_ref();
    let signer_key = signature
        .and_then(|signature| signing_key_of(state, &signature.signed_by));
    signature_state(
        signature,
        &render_workflow_document(workflow),
        signer_key.as_deref(),
    )
}

pub fn signed_workflow(
    state: &StoredState,
    workflow_id: WorkflowId,
) -> Result<&Workflow, ServerError> {
    let record = find_workflow(state, workflow_id)?;
    record
        .last_signed
        .as_ref()
        .filter(|signed| {
            read_signature_state(state, signed) == SignatureState::Signed
        })
        .ok_or_else(|| describe_unsigned(&record.current))
}

fn describe_unsigned(workflow: &Workflow) -> ServerError {
    ServerError::Conflict(format!(
        "the workflow {} is not signed",
        workflow.name
    ))
}

pub fn find_workflow(
    state: &StoredState,
    workflow_id: WorkflowId,
) -> Result<&WorkflowRecord, ServerError> {
    state
        .workflows
        .get(&workflow_id)
        .ok_or(ServerError::NotFound(UNKNOWN_WORKFLOW))
}
