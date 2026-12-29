use axum::Json;
use axum::extract::State;
use chrono::{DateTime, Utc};
use orchestration_api::catalog::WorkflowListing;
use orchestration_core::identifiers::DeviceId;

use crate::authentication::SignedRequest;
use crate::error::ServerError;
use crate::library_access::reaches_workspaces;
use crate::server::SharedServer;
use crate::stored_state::WorkflowRecord;

#[derive(Clone, Copy, Debug)]
pub struct ChangeStamp<'stamp> {
    pub at: DateTime<Utc>,
    pub by: &'stamp DeviceId,
}

pub async fn list_workflows(
    State(server): State<SharedServer>,
    request: SignedRequest,
) -> Result<Json<Vec<WorkflowListing>>, ServerError> {
    let caller_id = &request.caller.device_id;
    let listings = server.read(|state| {
        let visible_records = state.workflows.values().filter(|record| {
            reaches_workspaces(state, caller_id, &record.current.availability)
        });
        Ok(visible_records.map(describe_listing).collect())
    });
    Ok(Json(listings?))
}

pub fn stamp_change(record: &mut WorkflowRecord, stamp: ChangeStamp<'_>) {
    record.changed_at = Some(stamp.at);
    record.changed_by = Some(stamp.by.clone());
}

#[must_use]
pub fn describe_listing(record: &WorkflowRecord) -> WorkflowListing {
    WorkflowListing {
        workflow: record.current.clone(),
        signed_at: record.signed_at,
        changed_at: record.changed_at,
        changed_by: record.changed_by.clone(),
    }
}
