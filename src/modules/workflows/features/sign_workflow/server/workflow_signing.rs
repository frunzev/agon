use agon_shared::answering::{
    PathValue, ServerError, SignedRequest, parse_json_body,
};
use agon_shared::changes::{Change, ChangeTopic};
use agon_shared::ids::{DeviceId, WorkflowId};
use axum::Json;
use axum::extract::State;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::agents::require_workflow_change;
use crate::devices::{SharedServer, StoredState, signing_key_of};
use crate::tasks::drop_signing_requests;
use crate::workflows::features::sign_workflow::SignWorkflowRequest;
use crate::workflows::shared::{
    SignatureState, Workflow, WorkflowDocument, WorkflowSignature,
    read_document_state,
};

const UNKNOWN_WORKFLOW: &str = "the workflow";

pub async fn sign_workflow(
    State(server): State<SharedServer>,
    PathValue(workflow_uuid): PathValue<Uuid>,
    request: SignedRequest,
) -> Result<Json<Workflow>, ServerError> {
    request.caller.require_client()?;
    let sign_request: SignWorkflowRequest = parse_json_body(&request.body)?;
    let workflow_id = WorkflowId(workflow_uuid);
    let caller_id = &request.caller.device_id;
    let signature = &sign_request.signature;
    let workflow = server.apply(caller_id, |state, now| {
        require_workflow_change(state, caller_id, workflow_id)?;
        let signed =
            store_signature(state, workflow_id, caller_id, signature, now)?;
        drop_signing_requests(state, workflow_id);
        Ok(signed)
    })?;
    Ok(Json(workflow))
}

fn store_signature(
    state: &mut StoredState,
    workflow_id: WorkflowId,
    signer_id: &DeviceId,
    signature: &WorkflowSignature,
    now: DateTime<Utc>,
) -> Result<Change<Workflow>, ServerError> {
    if signature.signed_by != *signer_id {
        return Err(ServerError::Forbidden(
            "a device can only send its own signature",
        ));
    }
    let signer_key = signing_key_of(state, signer_id)
        .ok_or(ServerError::Forbidden("the signing device is not trusted"))?;
    let record = state
        .workflows
        .get_mut(&workflow_id)
        .ok_or(ServerError::NotFound(UNKNOWN_WORKFLOW))?;
    let document = WorkflowDocument {
        proof: signature.proof.clone(),
        ..WorkflowDocument::from(&record.current)
    };
    let offered_state =
        read_document_state(&document, Some(signature), Some(&signer_key));
    if offered_state != SignatureState::Signed {
        return Err(ServerError::Invalid(
            "the signature does not match the workflow document".to_owned(),
        ));
    }

    let signed = Workflow {
        signature: Some(signature.clone()),
        ..record.current.clone()
    };
    record.current = signed.clone();
    record.last_signed = Some(signed.clone());
    record.signed_at = Some(now);
    let event_text = format!("Signed workflow {}", signed.name);
    Ok(Change::recorded(signed, ChangeTopic::Workflows, event_text))
}
