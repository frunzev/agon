use orchestration_api::updates::ChangeTopic;
use orchestration_core::approval::{ApprovalAction, ApprovalRequest};
use orchestration_core::identifiers::{ApprovalId, WorkflowId, generate_uuid};
use orchestration_core::workflow::SignatureState;

use crate::events::append_notification;
use crate::stored_state::StoredState;
use crate::workflow_listings::ChangeStamp;
use crate::workflow_signatures::read_signature_state;

pub fn refresh_signing_request(
    state: &mut StoredState,
    workflow_id: WorkflowId,
    stamp: ChangeStamp<'_>,
) {
    if !waits_for_new_signature(state, workflow_id) {
        drop_signing_requests(state, workflow_id);
        return;
    }
    if is_signature_requested(state, workflow_id) {
        return;
    }

    let request = ApprovalRequest {
        id: ApprovalId(generate_uuid()),
        run_id: None,
        action: ApprovalAction::SignWorkflow { workflow_id },
        requested_by: stamp.by.clone(),
        requested_at: stamp.at,
        decision: None,
        is_withdrawn: false,
    };
    state.approvals.insert(request.id, request);
    append_notification(state, ChangeTopic::Approvals);
}

pub fn drop_signing_requests(
    state: &mut StoredState,
    workflow_id: WorkflowId,
) {
    let earlier_count = state.approvals.len();
    state
        .approvals
        .retain(|_, approval| !asks_to_sign(approval, workflow_id));

    if state.approvals.len() < earlier_count {
        append_notification(state, ChangeTopic::Approvals);
    }
}

#[must_use]
pub fn asks_to_sign(
    approval: &ApprovalRequest,
    workflow_id: WorkflowId,
) -> bool {
    approval.action == ApprovalAction::SignWorkflow { workflow_id }
}

fn is_signature_requested(
    state: &StoredState,
    workflow_id: WorkflowId,
) -> bool {
    state.approvals.values().any(|approval| {
        approval.decision.is_none() && asks_to_sign(approval, workflow_id)
    })
}

fn waits_for_new_signature(
    state: &StoredState,
    workflow_id: WorkflowId,
) -> bool {
    state.workflows.get(&workflow_id).is_some_and(|record| {
        let signature_state = read_signature_state(state, &record.current);
        record.last_signed.is_some()
            && signature_state != SignatureState::Signed
    })
}
