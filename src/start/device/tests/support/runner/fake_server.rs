use std::future::ready;
use std::path::Path;
use std::sync::Mutex;

use agon_modules::agents::{AgentChoice, ImproveSkillRequest};
use agon_modules::tasks::{
    ApprovalDecision, ClaimRequest, ClaimResponse, CreateApprovalRequest,
    ForgottenWork, GivenDecision, HeartbeatRequest, HeldStepMessages,
    RepositoryAccessRequest, RunAssignment, RunEvent, RunEventsRequest,
    RunnerServer, ServerError, StepInWork,
};
use agon_shared::ids::{AttachedFileId, RunId, SkillId};
use tokio::sync::Notify;

use crate::support::runner::assignments::take_next_assignment;
use crate::support::runner::held_files::HeldFiles;
use crate::support::runner::page_desk::PageDesk;
use crate::support::runner::person_messages::PersonMessages;
use crate::support::runner::recorded_state::RecordedState;
use crate::support::runner::server_refusals::{ServerCall, ServerRefusals};
use crate::support::runner::server_rules::{ApprovalAnswer, CancellationRule};
use crate::support::runner::support::hold;

#[derive(Debug)]
pub struct FakeServer {
    approval_answer: ApprovalAnswer,
    cancellation_rule: CancellationRule,
    person_messages: PersonMessages,
    forgotten_work: ForgottenWork,
    held_files: HeldFiles,
    pub pages: PageDesk,
    pub login_checks: Notify,
    is_refusing_skill_proposals: bool,
    pub refusals: ServerRefusals,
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
            pages: PageDesk::default(),
            login_checks: Notify::new(),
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
        let person_messages = self.person_messages.choosing(choice);
        Self {
            person_messages,
            ..self
        }
    }

    pub fn with_user_messages_once_logged(
        self,
        log_text: &str,
        texts: &[&str],
    ) -> Self {
        let person_messages =
            PersonMessages::saying(texts).once_logged(log_text);
        Self {
            person_messages,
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
        let state = hold(&self.state);
        let own = state.events.iter().filter(|(id, _event)| *id == run_id);
        own.map(|(_id, event)| event.clone()).collect()
    }

    pub fn approval_requests(&self) -> Vec<CreateApprovalRequest> {
        hold(&self.state).approval_requests.clone()
    }

    pub fn queued_count(&self) -> usize {
        hold(&self.state).queued_assignments.len()
    }

    fn is_cancelled_now(&self, step: &StepInWork) -> bool {
        let events = self.events_of(step.run_id);
        let approval_requests = self.approval_requests();
        let rule = &self.cancellation_rule;
        rule.is_met(step, &events, &approval_requests)
    }
}

impl RunnerServer for FakeServer {
    async fn wait_for_login_check(&self) {
        self.login_checks.notified().await;
    }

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
        request: &ClaimRequest,
    ) -> impl Future<Output = Result<ClaimResponse, ServerError>> + Send {
        let accepted = self.refusals.check_call(ServerCall::Claim);
        ready(accepted.map(|()| {
            let mut state = hold(&self.state);
            let Some(heartbeat) = state.heartbeats.last() else {
                return ClaimResponse { assignment: None };
            };
            let steps = &request.steps_in_work;
            let has_free_slot = steps.len() < heartbeat.slots_total as usize;
            let queue = &mut state.queued_assignments;
            let assignment = take_next_assignment(queue, steps, has_free_slot);
            ClaimResponse { assignment }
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
        let accepted = self.refusals.check_events(&events.events);
        if accepted.is_ok() {
            let posted =
                events.events.iter().map(|event| (run_id, event.clone()));
            hold(&self.state).events.extend(posted);
        }
        ready(accepted)
    }

    async fn request_approval_decision(
        &self,
        request: &CreateApprovalRequest,
    ) -> Result<GivenDecision, ServerError> {
        hold(&self.state).approval_requests.push(request.clone());
        self.approval_answer.decide().await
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
        step: &StepInWork,
    ) -> impl Future<Output = Result<HeldStepMessages, ServerError>> + Send
    {
        let accepted = self.refusals.check_call(ServerCall::MessageReading);
        let events = self.events_of(step.run_id);
        let messages = self.person_messages.shown_after(&events);
        let is_held = !self.is_cancelled_now(step);
        ready(accepted.map(|()| is_held.then_some(messages)))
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

    fn open_page(
        &self,
        page: &Path,
    ) -> impl Future<Output = Result<(), ServerError>> + Send {
        ready(self.pages.open(page))
    }

    fn is_step_taken_back(
        &self,
        step: &StepInWork,
    ) -> impl Future<Output = Result<bool, ServerError>> + Send {
        let accepted = self.refusals.check_call(ServerCall::CancellationCheck);
        ready(accepted.map(|()| self.is_cancelled_now(step)))
    }
}
