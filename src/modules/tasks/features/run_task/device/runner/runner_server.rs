use std::future::pending;
use std::path::Path;

use agon_shared::ids::{AttachedFileId, RunId, SkillId};
use thiserror::Error;

use crate::agents::ImproveSkillRequest;
use crate::tasks::shared::{
    ApprovalDecision, ChatMessage, ClaimRequest, ClaimResponse,
    CreateApprovalRequest, ForgottenWork, HeartbeatRequest,
    RepositoryAccessRequest, RunEventsRequest, StepInWork,
};

pub type HeldStepMessages = Option<Vec<ChatMessage>>;
pub type GivenDecision = Option<ApprovalDecision>;

#[derive(Clone, Debug, PartialEq, Eq, Error)]
#[error("the app server request failed: {reason}")]
pub struct ServerError {
    pub reason: String,
}

pub trait RunnerServer: Send + Sync + 'static {
    fn wait_for_login_check(&self) -> impl Future<Output = ()> + Send {
        pending()
    }

    fn send_heartbeat(
        &self,
        heartbeat: &HeartbeatRequest,
    ) -> impl Future<Output = Result<ForgottenWork, ServerError>> + Send;

    fn claim_next_run(
        &self,
        request: &ClaimRequest,
    ) -> impl Future<Output = Result<ClaimResponse, ServerError>> + Send;

    fn check_repository_access(
        &self,
        run_id: RunId,
        request: &RepositoryAccessRequest,
    ) -> impl Future<Output = Result<(), ServerError>> + Send;

    fn post_run_events(
        &self,
        run_id: RunId,
        events: &RunEventsRequest,
    ) -> impl Future<Output = Result<(), ServerError>> + Send;

    fn request_approval_decision(
        &self,
        request: &CreateApprovalRequest,
    ) -> impl Future<Output = Result<GivenDecision, ServerError>> + Send;

    fn propose_skill_improvement(
        &self,
        skill_id: SkillId,
        proposal: &ImproveSkillRequest,
    ) -> impl Future<Output = Result<(), ServerError>> + Send;

    fn read_user_messages(
        &self,
        step: &StepInWork,
    ) -> impl Future<Output = Result<HeldStepMessages, ServerError>> + Send;

    fn read_attached_file(
        &self,
        run_id: RunId,
        file_id: AttachedFileId,
    ) -> impl Future<Output = Result<Vec<u8>, ServerError>> + Send;

    fn save_attached_file(
        &self,
        run_id: RunId,
        contents: &[u8],
    ) -> impl Future<Output = Result<AttachedFileId, ServerError>> + Send;

    fn open_page(
        &self,
        page: &Path,
    ) -> impl Future<Output = Result<(), ServerError>> + Send;

    fn is_step_taken_back(
        &self,
        step: &StepInWork,
    ) -> impl Future<Output = Result<bool, ServerError>> + Send;
}
