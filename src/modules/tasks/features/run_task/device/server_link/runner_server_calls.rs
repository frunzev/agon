use std::path::Path;

use agon_shared::ids::{AttachedFileId, RunId, SkillId};

use super::approval_waiting::wait_for_decision;
use super::held_run_reading::{read_held_messages, read_held_run};
use super::node_runner_server::NodeRunnerServer;
use super::transient_retry::{retry_in_new_sessions, retry_transient};
use crate::agents::ImproveSkillRequest;
use crate::devices::{ComputerPermission, NodeError};
use crate::projects::open_in_browser;
use crate::tasks::features::run_task::{
    GivenDecision, HeldStepMessages, RunnerServer, ServerError,
};
use crate::tasks::shared::{
    ClaimRequest, ClaimResponse, CreateApprovalRequest, ForgottenWork,
    HeartbeatRequest, RepositoryAccessRequest, RunEventsRequest, StepInWork,
};

const PAGES_NOT_ALLOWED: &str = "opening pages is off on this computer. To \
    allow it, turn on \"Let agents open pages in your browser\" in the \
    settings of this computer";

impl RunnerServer for NodeRunnerServer {
    async fn wait_for_login_check(&self) {
        self.node().known_logins().wait_for_check().await;
    }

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
        let request =
            &self.find_claimed_run(run_id)?.name_as_stored(request)?;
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
        let workspace_id = self.find_claimed_workspace(step.run_id)?;
        retry_in_new_sessions(self.node(), |session| async move {
            read_held_messages(&session, step, workspace_id).await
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

    async fn open_page(&self, page: &Path) -> Result<(), ServerError> {
        let device_files = self.node().device_files();
        if !device_files.allows(ComputerPermission::OpenPages)? {
            let reason = PAGES_NOT_ALLOWED.to_owned();
            return Err(ServerError { reason });
        }
        open_in_browser(page).await.map_err(|problem| ServerError {
            reason: format!("the browser did not start: {problem}"),
        })
    }

    async fn is_step_taken_back(
        &self,
        step: &StepInWork,
    ) -> Result<bool, ServerError> {
        let read = self.node().ask_with_current_keys(|session| async move {
            read_held_run(&session, step).await
        });
        Ok(read.await?.is_none())
    }
}

impl From<NodeError> for ServerError {
    fn from(problem: NodeError) -> Self {
        Self {
            reason: problem.to_string(),
        }
    }
}
