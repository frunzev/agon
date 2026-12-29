use std::collections::VecDeque;

use agon_shared::ids::{RunId, SkillId};
use orchestration_api::catalog::ImproveSkillRequest;
use orchestration_api::work::{
    CreateApprovalRequest, HeartbeatRequest, RunAssignment, RunEvent,
};

#[derive(Debug, Default)]
pub struct RecordedState {
    pub queued_assignments: VecDeque<RunAssignment>,
    pub heartbeats: Vec<HeartbeatRequest>,
    pub events: Vec<(RunId, RunEvent)>,
    pub approval_requests: Vec<CreateApprovalRequest>,
    pub skill_proposals: Vec<(SkillId, ImproveSkillRequest)>,
}
