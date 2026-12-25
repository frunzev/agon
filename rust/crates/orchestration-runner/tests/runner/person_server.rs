use std::future::{Future, ready};
use std::sync::Mutex;

use chrono::DateTime;
use orchestration_api::catalog::ImproveSkillRequest;
use orchestration_api::work::{
    ClaimResponse, CreateApprovalRequest, ForgottenWork, HeartbeatRequest,
    RepositoryAccessRequest, RunEvent, RunEventsRequest,
};
use orchestration_core::approval::ApprovalDecision;
use orchestration_core::identifiers::{RunId, SkillId};
use orchestration_core::run::{AgentQuestion, ChatAuthor, ChatMessage};
use orchestration_runner::runner_server::{RunnerServer, ServerError};

use crate::fake_server::FakeServer;
use crate::server_refusals::refuse;
use crate::support::hold;

pub struct PersonServer {
    recording: FakeServer,
    answers: Vec<String>,
    allowed_access_checks: usize,
    access_requests: Mutex<Vec<RepositoryAccessRequest>>,
}

impl PersonServer {
    pub fn answering(answers: Vec<String>) -> Self {
        Self {
            recording: FakeServer::with_queue(Vec::new()),
            answers,
            allowed_access_checks: usize::MAX,
            access_requests: Mutex::new(Vec::new()),
        }
    }

    pub fn allowing_access_checks(allowed_access_checks: usize) -> Self {
        Self {
            allowed_access_checks,
            ..Self::answering(Vec::new())
        }
    }

    pub fn events_of(&self, run_id: RunId) -> Vec<RunEvent> {
        self.recording.events_of(run_id)
    }

    pub fn access_requests(&self) -> Vec<RepositoryAccessRequest> {
        hold(&self.access_requests).clone()
    }

    pub fn questions_of(&self, run_id: RunId) -> Vec<AgentQuestion> {
        let mut questions = Vec::new();
        for event in self.events_of(run_id) {
            if let RunEvent::QuestionAsked { question, .. } = event {
                questions.push(question);
            }
        }
        questions
    }
}

fn say_as_person(text: &str) -> ChatMessage {
    ChatMessage {
        at: DateTime::UNIX_EPOCH,
        author: ChatAuthor::You,
        text: text.to_owned(),
        is_error: false,
        waiting_to_send: true,
        choice: None,
        read_at: None,
    }
}

impl RunnerServer for PersonServer {
    async fn send_heartbeat(
        &self,
        heartbeat: &HeartbeatRequest,
    ) -> Result<ForgottenWork, ServerError> {
        self.recording.send_heartbeat(heartbeat).await
    }

    async fn claim_next_run(&self) -> Result<ClaimResponse, ServerError> {
        self.recording.claim_next_run().await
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
    ) -> Result<ApprovalDecision, ServerError> {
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

    fn read_user_messages(
        &self,
        run_id: RunId,
    ) -> impl Future<Output = Result<Vec<ChatMessage>, ServerError>> + Send
    {
        let question_count = self.questions_of(run_id).len();
        let mut messages = Vec::new();
        for answer in self.answers.iter().take(question_count) {
            messages.push(say_as_person(answer));
        }
        ready(Ok(messages))
    }

    fn is_run_stopped(
        &self,
        run_id: RunId,
    ) -> impl Future<Output = Result<bool, ServerError>> + Send {
        ready(Ok(self.questions_of(run_id).len() > self.answers.len()))
    }
}
