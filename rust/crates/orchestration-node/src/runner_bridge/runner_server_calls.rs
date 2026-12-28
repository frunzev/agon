use orchestration_api::catalog::ImproveSkillRequest;
use orchestration_api::work::{
    ClaimRequest, ClaimResponse, CreateApprovalRequest, ForgottenWork,
    HeartbeatRequest, RepositoryAccessRequest, RunEventsRequest, StepInWork,
};
use orchestration_core::identifiers::{AttachedFileId, RunId, SkillId};
use orchestration_runner::runner_server::{
    GivenDecision, HeldStepMessages, RunnerServer, ServerError,
};

use super::approval_waiting::wait_for_decision;
use super::held_run_reading::{read_held_messages, read_held_run};
use super::node_runner_server::NodeRunnerServer;
use super::transient_retry::{retry_in_new_sessions, retry_transient};
use crate::node_error::NodeError;

impl RunnerServer for NodeRunnerServer {
    async fn send_heartbeat(
        &self,
        heartbeat: &HeartbeatRequest,
    ) -> Result<ForgottenWork, ServerError> {
        self.announce(heartbeat).await.map_err(ServerError::from)
    }

    async fn claim_next_run(
        &self,
        request: &ClaimRequest,
    ) -> Result<ClaimResponse, ServerError> {
        self.claim(request).await.map_err(ServerError::from)
    }

    async fn check_repository_access(
        &self,
        run_id: RunId,
        request: &RepositoryAccessRequest,
    ) -> Result<(), ServerError> {
        retry_in_new_sessions(self.node(), |session| async move {
            let client = session.client();
            client.check_repository_access(run_id, request).await
        })
        .await
        .map_err(ServerError::from)
    }

    async fn post_run_events(
        &self,
        run_id: RunId,
        events: &RunEventsRequest,
    ) -> Result<(), ServerError> {
        retry_transient(|| self.post_sealed(run_id, events))
            .await
            .map_err(ServerError::from)
    }

    async fn request_approval_decision(
        &self,
        request: &CreateApprovalRequest,
    ) -> Result<GivenDecision, ServerError> {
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
        step: &StepInWork,
    ) -> Result<HeldStepMessages, ServerError> {
        retry_in_new_sessions(self.node(), |session| async move {
            read_held_messages(&session, step).await
        })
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

    async fn is_step_taken_back(
        &self,
        step: &StepInWork,
    ) -> Result<bool, ServerError> {
        let session = self.node().open_session()?;
        let held_run = read_held_run(&session, step).await?;
        Ok(held_run.is_none())
    }
}

impl From<NodeError> for ServerError {
    fn from(problem: NodeError) -> Self {
        Self {
            reason: problem.to_string(),
        }
    }
}
