use std::collections::VecDeque;

use orchestration_api::catalog::ImproveSkillRequest;
use orchestration_api::work::{
    CreateApprovalRequest, HeartbeatRequest, RunAssignment, RunEvent,
};
use orchestration_core::identifiers::{RunId, SkillId};

#[derive(Debug, Default)]
pub struct RecordedState {
    pub queued_assignments: VecDeque<RunAssignment>,
    pub heartbeats: Vec<HeartbeatRequest>,
    pub events: Vec<(RunId, RunEvent)>,
    pub approval_requests: Vec<CreateApprovalRequest>,
    pub skill_proposals: Vec<(SkillId, ImproveSkillRequest)>,
}
