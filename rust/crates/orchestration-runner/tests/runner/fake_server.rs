use std::collections::VecDeque;
use std::future::{pending, ready};
use std::path::Path;
use std::sync::Mutex;

use orchestration_api::catalog::ImproveSkillRequest;
use orchestration_api::work::{
    ClaimResponse, CreateApprovalRequest, ForgottenWork, HeartbeatRequest,
    RepositoryAccessRequest, RunAssignment, RunEvent, RunEventsRequest,
};
use orchestration_core::agent_choice::AgentChoice;
use orchestration_core::approval::ApprovalDecision;
use orchestration_core::identifiers::{AttachedFileId, RunId, SkillId};
use orchestration_core::run::ChatMessage;
use orchestration_runner::runner_server::{RunnerServer, ServerError};

use crate::event_queries::{asked_questions, has_logged};
use crate::held_files::HeldFiles;
use crate::person_messages::PersonMessages;
use crate::server_refusals::{ServerCall, ServerRefusals};
use crate::server_rules::{ApprovalAnswer, CancellationRule};
use crate::support::hold;

#[derive(Debug, Default)]
struct RecordedState {
    queued_assignments: VecDeque<RunAssignment>,
    heartbeats: Vec<HeartbeatRequest>,
    events: Vec<(RunId, RunEvent)>,
    approval_requests: Vec<CreateApprovalRequest>,
    skill_proposals: Vec<(SkillId, ImproveSkillRequest)>,
}

#[derive(Debug)]
pub struct FakeServer {
    approval_answer: ApprovalAnswer,
    cancellation_rule: CancellationRule,
    person_messages: PersonMessages,
    forgotten_work: ForgottenWork,
    held_files: HeldFiles,
    is_refusing_skill_proposals: bool,
    refusals: ServerRefusals,
    state: Mutex<RecordedState>,
}

impl FakeServer {
    pub fn with_queue(assignments: Vec<RunAssignment>) -> Self {
        let state = RecordedState {
            queued_assignments: assignments.into(),
            ..RecordedState::default()
        };
        Self {
            approval_answer: ApprovalAnswer::Decide(
                ApprovalDecision::Approved,
            ),
            cancellation_rule: CancellationRule::Never,
            person_messages: PersonMessages::saying(&[]),
            forgotten_work: ForgottenWork::default(),
            held_files: HeldFiles::default(),
            is_refusing_skill_proposals: false,
            refusals: ServerRefusals::none(),
            state: Mutex::new(state),
        }
    }

    pub fn answering_approvals(self, approval_answer: ApprovalAnswer) -> Self {
        Self {
            approval_answer,
            ..self
        }
    }

    pub fn cancelling(self, cancellation_rule: CancellationRule) -> Self {
        Self {
            cancellation_rule,
            ..self
        }
    }

    pub fn with_user_messages(self, texts: &[&str]) -> Self {
        Self {
            person_messages: PersonMessages::saying(texts),
            ..self
        }
    }

    pub fn with_message_choice(self, choice: &AgentChoice) -> Self {
        Self {
            person_messages: self.person_messages.choosing(choice),
            ..self
        }
    }

    pub fn with_user_messages_once_logged(
        self,
        log_text: &str,
        texts: &[&str],
    ) -> Self {
        let person_messages = PersonMessages::saying(texts);
        Self {
            person_messages: person_messages.once_logged(log_text),
            ..self
        }
    }

    pub fn answering_questions(self, answers: &[&str]) -> Self {
        let person_messages = PersonMessages::saying(answers);
        Self {
            person_messages: person_messages.one_per_question(),
            cancellation_rule: CancellationRule::WhenAskedMoreThan(
                answers.len(),
            ),
            ..self
        }
    }

    pub fn forgetting(self, forgotten_work: ForgottenWork) -> Self {
        Self {
            forgotten_work,
            ..self
        }
    }

    pub fn holding_file(
        self,
        file_id: AttachedFileId,
        contents: &[u8],
    ) -> Self {
        self.held_files.save(file_id, contents);
        self
    }

    pub fn planting_link_while_read(
        self,
        place: &Path,
        target: &Path,
    ) -> Self {
        let held_files =
            self.held_files.planting_link_while_read(place, target);
        Self { held_files, ..self }
    }

    pub fn refusing_skill_proposals(self) -> Self {
        Self {
            is_refusing_skill_proposals: true,
            ..self
        }
    }

    pub fn refusing(self, refusals: ServerRefusals) -> Self {
        Self { refusals, ..self }
    }

    pub fn skill_proposals(&self) -> Vec<(SkillId, ImproveSkillRequest)> {
        hold(&self.state).skill_proposals.clone()
    }

    pub fn heartbeats(&self) -> Vec<HeartbeatRequest> {
        hold(&self.state).heartbeats.clone()
    }

    pub fn events_of(&self, run_id: RunId) -> Vec<RunEvent> {
        let mut run_events = Vec::new();
        for (event_run_id, event) in &hold(&self.state).events {
            if *event_run_id == run_id {
                run_events.push(event.clone());
            }
        }
        run_events
    }

    pub fn approval_requests(&self) -> Vec<CreateApprovalRequest> {
        hold(&self.state).approval_requests.clone()
    }

    pub fn queued_count(&self) -> usize {
        hold(&self.state).queued_assignments.len()
    }

    fn is_cancelled_now(&self, run_id: RunId) -> bool {
        let events = self.events_of(run_id);
        match &self.cancellation_rule {
            CancellationRule::Never => false,
            CancellationRule::WhenLogContains(text) => {
                has_logged(&events, text)
            }
            CancellationRule::WhenApprovalRequested => hold(&self.state)
                .approval_requests
                .iter()
                .any(|request| request.run_id == Some(run_id)),
            CancellationRule::WhenAskedMoreThan(answer_count) => {
                asked_questions(&events).len() > *answer_count
            }
        }
    }
}

impl RunnerServer for FakeServer {
    fn send_heartbeat(
        &self,
        heartbeat: &HeartbeatRequest,
    ) -> impl Future<Output = Result<ForgottenWork, ServerError>> + Send {
        hold(&self.state).heartbeats.push(heartbeat.clone());
        let accepted = self.refusals.check_call(ServerCall::Heartbeat);
        ready(accepted.map(|()| self.forgotten_work.clone()))
    }

    fn claim_next_run(
        &self,
    ) -> impl Future<Output = Result<ClaimResponse, ServerError>> + Send {
        let accepted = self.refusals.check_call(ServerCall::Claim);
        ready(accepted.map(|()| ClaimResponse {
            assignment: hold(&self.state).queued_assignments.pop_front(),
        }))
    }

    fn check_repository_access(
        &self,
        _run_id: RunId,
        _request: &RepositoryAccessRequest,
    ) -> impl Future<Output = Result<(), ServerError>> + Send {
        ready(Ok(()))
    }

    fn post_run_events(
        &self,
        run_id: RunId,
        events: &RunEventsRequest,
    ) -> impl Future<Output = Result<(), ServerError>> + Send {
        if let Err(refusal) = self.refusals.check_events(&events.events) {
            return ready(Err(refusal));
        }
        let mut state = hold(&self.state);
        for event in &events.events {
            state.events.push((run_id, event.clone()));
        }
        ready(Ok(()))
    }

    async fn request_approval_decision(
        &self,
        request: &CreateApprovalRequest,
    ) -> Result<ApprovalDecision, ServerError> {
        hold(&self.state).approval_requests.push(request.clone());
        match self.approval_answer {
            ApprovalAnswer::Decide(decision) => Ok(decision),
            ApprovalAnswer::NeverDecide => pending().await,
        }
    }

    fn propose_skill_improvement(
        &self,
        skill_id: SkillId,
        proposal: &ImproveSkillRequest,
    ) -> impl Future<Output = Result<(), ServerError>> + Send {
        let proposed = (skill_id, proposal.clone());
        hold(&self.state).skill_proposals.push(proposed);
        if self.is_refusing_skill_proposals {
            let reason = "agents may not improve this skill".to_owned();
            return ready(Err(ServerError { reason }));
        }
        ready(Ok(()))
    }

    fn read_user_messages(
        &self,
        run_id: RunId,
    ) -> impl Future<Output = Result<Vec<ChatMessage>, ServerError>> + Send
    {
        let accepted = self.refusals.check_call(ServerCall::MessageReading);
        ready(accepted.map(|()| {
            let events = self.events_of(run_id);
            self.person_messages.shown_after(&events)
        }))
    }

    fn read_attached_file(
        &self,
        _run_id: RunId,
        file_id: AttachedFileId,
    ) -> impl Future<Output = Result<Vec<u8>, ServerError>> + Send {
        ready(self.held_files.read(file_id))
    }

    fn save_attached_file(
        &self,
        _run_id: RunId,
        contents: &[u8],
    ) -> impl Future<Output = Result<AttachedFileId, ServerError>> + Send {
        let accepted = self.refusals.check_call(ServerCall::FileSaving);
        ready(accepted.map(|()| self.held_files.save_new(contents)))
    }

    fn is_run_stopped(
        &self,
        run_id: RunId,
    ) -> impl Future<Output = Result<bool, ServerError>> + Send {
        let accepted = self.refusals.check_call(ServerCall::CancellationCheck);
        ready(accepted.map(|()| self.is_cancelled_now(run_id)))
    }
}
