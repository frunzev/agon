use orchestration_api::catalog::ImproveSkillRequest;
use orchestration_api::work::{
    ClaimResponse, CreateApprovalRequest, ForgottenWork, HeartbeatRequest,
    RepositoryAccessRequest, RunEventsRequest,
};
use orchestration_core::approval::ApprovalDecision;
use orchestration_core::identifiers::{AttachedFileId, RunId, SkillId};
use orchestration_core::run::ChatMessage;
use orchestration_runner::runner_server::{RunnerServer, ServerError};

use super::approval_waiting::wait_for_decision;
use super::node_runner_server::NodeRunnerServer;
use crate::node_error::NodeError;

impl RunnerServer for NodeRunnerServer {
    async fn send_heartbeat(
        &self,
        heartbeat: &HeartbeatRequest,
    ) -> Result<ForgottenWork, ServerError> {
        self.announce(heartbeat).await.map_err(ServerError::from)
    }

    async fn claim_next_run(&self) -> Result<ClaimResponse, ServerError> {
        self.claim().await.map_err(ServerError::from)
    }

    async fn check_repository_access(
        &self,
        run_id: RunId,
        request: &RepositoryAccessRequest,
    ) -> Result<(), ServerError> {
        let session = self.node().open_session()?;
        session
            .client()
            .check_repository_access(run_id, request)
            .await
            .map_err(ServerError::from)
    }

    async fn post_run_events(
        &self,
        run_id: RunId,
        events: &RunEventsRequest,
    ) -> Result<(), ServerError> {
        self.post_sealed(run_id, events)
            .await
            .map_err(ServerError::from)
    }

    async fn request_approval_decision(
        &self,
        request: &CreateApprovalRequest,
    ) -> Result<ApprovalDecision, ServerError> {
        wait_for_decision(self, request)
            .await
            .map_err(ServerError::from)
    }

    async fn propose_skill_improvement(
        &self,
        skill_id: SkillId,
        proposal: &ImproveSkillRequest,
    ) -> Result<(), ServerError> {
        self.hand_over_sealed_improvement(skill_id, proposal)
            .await
            .map_err(ServerError::from)
    }

    async fn read_user_messages(
        &self,
        run_id: RunId,
    ) -> Result<Vec<ChatMessage>, ServerError> {
        self.read_opened_user_messages(run_id)
            .await
            .map_err(ServerError::from)
    }

    async fn read_attached_file(
        &self,
        run_id: RunId,
        file_id: AttachedFileId,
    ) -> Result<Vec<u8>, ServerError> {
        self.read_opened_file(run_id, file_id)
            .await
            .map_err(ServerError::from)
    }

    async fn save_attached_file(
        &self,
        run_id: RunId,
        contents: &[u8],
    ) -> Result<AttachedFileId, ServerError> {
        self.save_sealed_file(run_id, contents)
            .await
            .map_err(ServerError::from)
    }

    async fn is_run_stopped(
        &self,
        run_id: RunId,
    ) -> Result<bool, ServerError> {
        self.read_whether_stopped(run_id)
            .await
            .map_err(ServerError::from)
    }
}

impl From<NodeError> for ServerError {
    fn from(problem: NodeError) -> Self {
        Self {
            reason: problem.to_string(),
        }
    }
}
