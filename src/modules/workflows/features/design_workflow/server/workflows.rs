use agon_shared::answering::{
    PathValue, ServerError, SignedRequest, parse_json_body,
};
use agon_shared::changes::{Change, ChangeTopic};
use agon_shared::ids::{DeviceId, WorkflowId};
use agon_shared::names::validate_name;
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use uuid::Uuid;

use super::workflow_listings::{ChangeStamp, stamp_change};
use super::workflow_signatures::{
    UNKNOWN_WORKFLOW, find_workflow, read_signature_state,
};
use crate::agents::{require_whole_availability, require_workflow_change};
use crate::devices::{SharedServer, StoredState, WorkflowRecord};
use crate::tasks::refresh_signing_request;
use crate::workflows::features::design_workflow::SaveWorkflowRequest;
use crate::workflows::shared::{SignatureState, Workflow, validate_workflow};

const NO_SIGNED_VERSION: &str = "the workflow has no signed version";

pub async fn create_workflow(
    State(server): State<SharedServer>,
    request: SignedRequest,
) -> Result<(StatusCode, Json<Workflow>), ServerError> {
    request.caller.require_client()?;
    let save_request: SaveWorkflowRequest = parse_json_body(&request.body)?;
    let caller_id = &request.caller.device_id;
    let workflow =
        apply_stamped_change(&server, caller_id, |state, stamp| {
            add_workflow(state, &save_request.workflow, stamp)
        })?;
    Ok((StatusCode::CREATED, Json(workflow)))
}

pub async fn update_workflow(
    State(server): State<SharedServer>,
    PathValue(workflow_uuid): PathValue<Uuid>,
    request: SignedRequest,
) -> Result<Json<Workflow>, ServerError> {
    request.caller.require_client()?;
    let save_request: SaveWorkflowRequest = parse_json_body(&request.body)?;
    let workflow_id = WorkflowId(workflow_uuid);
    let caller_id = &request.caller.device_id;
    let workflow =
        apply_stamped_change(&server, caller_id, |state, stamp| {
            require_workflow_change(state, caller_id, workflow_id)?;
            change_workflow(state, workflow_id, &save_request.workflow, stamp)
        })?;
    Ok(Json(workflow))
}

pub async fn discard_workflow_change(
    State(server): State<SharedServer>,
    PathValue(workflow_uuid): PathValue<Uuid>,
    request: SignedRequest,
) -> Result<Json<Workflow>, ServerError> {
    request.caller.require_client()?;
    let workflow_id = WorkflowId(workflow_uuid);
    let caller_id = &request.caller.device_id;
    let workflow =
        apply_stamped_change(&server, caller_id, |state, stamp| {
            require_workflow_change(state, caller_id, workflow_id)?;
            restore_signed_version(state, workflow_id, stamp)
        })?;
    Ok(Json(workflow))
}

fn apply_stamped_change(
    server: &SharedServer,
    caller_id: &DeviceId,
    change: impl FnOnce(
        &mut StoredState,
        ChangeStamp<'_>,
    ) -> Result<Change<Workflow>, ServerError>,
) -> Result<Workflow, ServerError> {
    server.apply(caller_id, |state, now| {
        let stamp = ChangeStamp {
            at: now,
            by: caller_id,
        };
        let changed = change(state, stamp)?;
        let availability = &changed.outcome.availability;
        require_whole_availability(state, caller_id, availability)?;
        refresh_signing_request(state, changed.outcome.id, stamp);
        Ok(changed)
    })
}

fn describe_unverifiable(workflow: &Workflow) -> ServerError {
    ServerError::Conflict(format!(
        "the signed version of workflow {} can no longer be checked, \
         so it cannot be restored; sign this version instead",
        workflow.name
    ))
}

fn check_workflow(workflow: &Workflow) -> Result<(), ServerError> {
    validate_name(&workflow.name)?;
    validate_workflow(workflow)?;
    Ok(())
}

fn add_workflow(
    state: &mut StoredState,
    workflow: &Workflow,
    stamp: ChangeStamp<'_>,
) -> Result<Change<Workflow>, ServerError> {
    check_workflow(workflow)?;
    if state.workflows.contains_key(&workflow.id) {
        return Err(ServerError::Conflict(
            "the workflow already exists".to_owned(),
        ));
    }
    let unsigned = Workflow {
        signature: None,
        ..workflow.clone()
    };
    let mut record = WorkflowRecord {
        current: unsigned.clone(),
        last_signed: None,
        signed_at: None,
        changed_at: None,
        changed_by: None,
    };
    stamp_change(&mut record, stamp);
    state.workflows.insert(unsigned.id, record);
    let event_text = format!("Created workflow {}", unsigned.name);
    Ok(Change::recorded(
        unsigned,
        ChangeTopic::Workflows,
        event_text,
    ))
}

fn change_workflow(
    state: &mut StoredState,
    workflow_id: WorkflowId,
    workflow: &Workflow,
    stamp: ChangeStamp<'_>,
) -> Result<Change<Workflow>, ServerError> {
    if workflow.id != workflow_id {
        return Err(ServerError::Invalid(
            "the workflow id does not match the address".to_owned(),
        ));
    }
    check_workflow(workflow)?;
    let record = state
        .workflows
        .get_mut(&workflow_id)
        .ok_or(ServerError::NotFound(UNKNOWN_WORKFLOW))?;
    let changed = Workflow {
        signature: record.current.signature.clone(),
        ..workflow.clone()
    };
    record.current = changed.clone();
    stamp_change(record, stamp);
    let event_text = format!("Changed workflow {}", changed.name);
    Ok(Change::recorded(
        changed,
        ChangeTopic::Workflows,
        event_text,
    ))
}

fn restore_signed_version(
    state: &mut StoredState,
    workflow_id: WorkflowId,
    stamp: ChangeStamp<'_>,
) -> Result<Change<Workflow>, ServerError> {
    let signed_version =
        find_workflow(state, workflow_id)?.last_signed.clone();
    let Some(restored) = signed_version else {
        return Err(ServerError::Conflict(NO_SIGNED_VERSION.to_owned()));
    };
    if read_signature_state(state, &restored) != SignatureState::Signed {
        return Err(describe_unverifiable(&restored));
    }

    let record = state
        .workflows
        .get_mut(&workflow_id)
        .ok_or(ServerError::NotFound(UNKNOWN_WORKFLOW))?;
    record.current = restored.clone();
    stamp_change(record, stamp);
    let event_text =
        format!("Discarded changes to workflow {}", restored.name);
    Ok(Change::recorded(
        restored,
        ChangeTopic::Workflows,
        event_text,
    ))
}
