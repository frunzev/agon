use std::future::{Future, ready};
use std::path::Path;
use std::sync::Mutex;

use orchestration_api::catalog::ImproveSkillRequest;
use orchestration_api::work::{
    ClaimRequest, ClaimResponse, CreateApprovalRequest, ForgottenWork,
    HeartbeatRequest, RepositoryAccessRequest, RunEvent, RunEventsRequest,
    StepInWork,
};
use orchestration_core::identifiers::{AttachedFileId, RunId, SkillId};
use orchestration_runner::runner_server::{
    GivenDecision, HeldStepMessages, RunnerServer, ServerError,
};

use crate::fake_server::FakeServer;
use crate::server_refusals::refuse;
use crate::support::hold;

pub struct AccessCheckingServer {
    recording: FakeServer,
    allowed_access_checks: usize,
    access_requests: Mutex<Vec<RepositoryAccessRequest>>,
}

impl AccessCheckingServer {
    pub fn allowing_checks(allowed_access_checks: usize) -> Self {
        Self {
            recording: FakeServer::with_queue(Vec::new()),
            allowed_access_checks,
            access_requests: Mutex::new(Vec::new()),
        }
    }

    pub fn events_of(&self, run_id: RunId) -> Vec<RunEvent> {
        self.recording.events_of(run_id)
    }

    pub fn access_requests(&self) -> Vec<RepositoryAccessRequest> {
        hold(&self.access_requests).clone()
    }
}

impl RunnerServer for AccessCheckingServer {
    async fn send_heartbeat(
        &self,
        heartbeat: &HeartbeatRequest,
    ) -> Result<ForgottenWork, ServerError> {
        self.recording.send_heartbeat(heartbeat).await
    }

    async fn claim_next_run(
        &self,
        request: &ClaimRequest,
    ) -> Result<ClaimResponse, ServerError> {
        self.recording.claim_next_run(request).await
    }

    fn check_repository_access(
        &self,
        _run_id: RunId,
        request: &RepositoryAccessRequest,
    ) -> impl Future<Output = Result<(), ServerError>> + Send {
        let mut access_requests = hold(&self.access_requests);
        access_requests.push(request.clone());
        if access_requests.len() > self.allowed_access_checks {
            return ready(Err(refuse()));
        }
        ready(Ok(()))
    }

    async fn post_run_events(
        &self,
        run_id: RunId,
        events: &RunEventsRequest,
    ) -> Result<(), ServerError> {
        self.recording.post_run_events(run_id, events).await
    }

    async fn request_approval_decision(
        &self,
        request: &CreateApprovalRequest,
    ) -> Result<GivenDecision, ServerError> {
        self.recording.request_approval_decision(request).await
    }

    async fn propose_skill_improvement(
        &self,
        skill_id: SkillId,
        proposal: &ImproveSkillRequest,
    ) -> Result<(), ServerError> {
        let recording = &self.recording;
        recording
            .propose_skill_improvement(skill_id, proposal)
            .await
    }

    async fn read_user_messages(
        &self,
        step: &StepInWork,
    ) -> Result<HeldStepMessages, ServerError> {
        self.recording.read_user_messages(step).await
    }

    async fn read_attached_file(
        &self,
        run_id: RunId,
        file_id: AttachedFileId,
    ) -> Result<Vec<u8>, ServerError> {
        self.recording.read_attached_file(run_id, file_id).await
    }

    async fn save_attached_file(
        &self,
        run_id: RunId,
        contents: &[u8],
    ) -> Result<AttachedFileId, ServerError> {
        self.recording.save_attached_file(run_id, contents).await
    }

    async fn open_page(&self, page: &Path) -> Result<(), ServerError> {
        self.recording.open_page(page).await
    }

    async fn is_step_taken_back(
        &self,
        step: &StepInWork,
    ) -> Result<bool, ServerError> {
        self.recording.is_step_taken_back(step).await
    }
}
