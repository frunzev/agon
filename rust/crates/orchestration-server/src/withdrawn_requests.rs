use std::collections::BTreeMap;

use orchestration_api::updates::ChangeTopic;
use orchestration_core::approval::{ApprovalAction, ApprovalRequest};
use orchestration_core::identifiers::{ApprovalId, RunId};

use crate::events::append_notification;
use crate::lost_steps::find_steps_held_by;
use crate::stored_state::{RunRecord, StoredState};

pub fn is_forsaken(record: &RunRecord, approval: &ApprovalRequest) -> bool {
    let asker = &approval.requested_by;
    ends_with_its_work(approval)
        && find_steps_held_by(record, asker).is_empty()
}

pub fn withdraw_forsaken_requests(
    state: &mut StoredState,
    record: &RunRecord,
) {
    let run_id = record.run.id;
    let mut has_changed = false;
    for approval in state.approvals.values_mut() {
        if approval.run_id == Some(run_id) && is_forsaken(record, approval) {
            approval.is_withdrawn = true;
            has_changed = true;
        }
    }
    if has_changed {
        append_notification(state, ChangeTopic::Approvals);
    }
}

pub fn withdraw_earlier_requests(
    mut approvals: BTreeMap<ApprovalId, ApprovalRequest>,
    runs: &BTreeMap<RunId, RunRecord>,
) -> BTreeMap<ApprovalId, ApprovalRequest> {
    for approval in approvals.values_mut() {
        let record = approval.run_id.and_then(|run_id| runs.get(&run_id));
        if record.is_some_and(|record| is_forsaken(record, approval)) {
            approval.is_withdrawn = true;
        }
    }
    approvals
}

fn ends_with_its_work(approval: &ApprovalRequest) -> bool {
    let is_skill_proposal =
        matches!(approval.action, ApprovalAction::ImproveSkill { .. });
    approval.is_waiting() && !is_skill_proposal
}
