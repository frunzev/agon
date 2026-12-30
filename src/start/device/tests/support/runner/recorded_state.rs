use std::collections::VecDeque;

use agon_modules::agents::ImproveSkillRequest;
use agon_modules::tasks::{
    CreateApprovalRequest, HeartbeatRequest, RunAssignment, RunEvent,
};
use agon_shared::ids::{RunId, SkillId};

#[derive(Debug, Default)]
pub struct RecordedState {
    pub queued_assignments: VecDeque<RunAssignment>,
    pub heartbeats: Vec<HeartbeatRequest>,
    pub events: Vec<(RunId, RunEvent)>,
    pub approval_requests: Vec<CreateApprovalRequest>,
    pub skill_proposals: Vec<(SkillId, ImproveSkillRequest)>,
}
