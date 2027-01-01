use std::collections::BTreeMap;

use agon_modules::tasks::{
    ChatMessage, Run, RunAssignment, RunEvent, RunFailure, RunStatus,
    StepStatus, is_message_for, is_run_finished, is_run_stopped,
};
use agon_modules::workflows::Workflow;
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::server::chat_follow_up_properties::desk_parts::{
    DeskMove, REPEATED_ROUNDS, REVIEW_STEP, StepAtWork, Talk, WorkStage,
    check_every_message_was_read, count_messages_for,
};
use crate::support::server_properties::branching_fixtures::{
    BranchingRun, claim_step, find_step, finish_claimed_step,
    start_branching_run,
};
use crate::support::server_properties::follow_up_fixtures::{
    person_message, send_message,
};
use crate::support::server_properties::run_fixtures::post_events;
use crate::support::server_properties::run_requests::cancel_run;
use crate::support::server_properties::test_client::TestServer;

const ENOUGH_SLOTS: u32 = 200;
const FAILURE_REASON: &str = "the agent exited with code 1";
const CHANGES_OUTCOME: &str = "changes";
const APPROVED_OUTCOME: &str = "approved";

pub struct SessionDesk<'test> {
    test: &'test TestServer,
    started: BranchingRun,
    run: Run,
    at_work: Vec<StepAtWork>,
    talks: BTreeMap<String, Talk>,
    last_computers: BTreeMap<String, usize>,
    written_to: Vec<Option<String>>,
    opened_sessions: usize,
}

impl<'test> SessionDesk<'test> {
    pub async fn open(
        test: &'test TestServer,
        workflow: Workflow,
        computer_count: u8,
    ) -> Self {
        let started =
            start_branching_run(test, workflow, computer_count, ENOUGH_SLOTS)
                .await;
        Self {
            test,
            run: started.run.clone(),
            started,
            at_work: Vec::new(),
            talks: BTreeMap::new(),
            last_computers: BTreeMap::new(),
            written_to: Vec::new(),
            opened_sessions: 0,
        }
    }

    pub async fn play(
        &mut self,
        desk_move: DeskMove,
    ) -> Result<(), TestCaseError> {
        let is_idle = self.at_work.is_empty();
        let is_finished = is_run_finished(self.run.status);
        match desk_move {
            DeskMove::Claim { computer } => self.claim(computer).await?,
            DeskMove::GoOn { position } if !is_idle => {
                self.go_on(position).await;
            }
            DeskMove::Fail { position } if !is_idle => {
                self.fail(position).await;
            }
            DeskMove::Stop if !is_finished => self.stop().await,
            DeskMove::Write { reader } => self.write(reader).await,
            _ => {}
        }
        Ok(())
    }

    pub async fn finish_all(&mut self) -> Result<RunStatus, TestCaseError> {
        if is_run_stopped(self.run.status) {
            self.write(None).await;
        }
        while !is_run_finished(self.run.status) {
            for computer in 0..self.started.runners.len() {
                self.claim(computer).await?;
            }
            prop_assert!(!self.at_work.is_empty(), "{:?}", self.run.steps);
            self.go_on(0).await;
        }
        check_every_message_was_read(&self.run)?;
        Ok(self.run.status)
    }

    async fn claim(&mut self, computer: usize) -> Result<(), TestCaseError> {
        let computer = computer % self.started.runners.len();
        let runner = &self.started.runners[computer];
        let Some(assignment) = claim_step(self.test, runner).await else {
            return Ok(());
        };
        self.check_talk(computer, &assignment)?;
        self.last_computers
            .insert(assignment.step_name.clone(), computer);
        self.at_work.push(StepAtWork {
            assignment,
            computer,
            stage: WorkStage::Claimed,
        });
        Ok(())
    }

    fn check_talk(
        &self,
        computer: usize,
        assignment: &RunAssignment,
    ) -> Result<(), TestCaseError> {
        let step_name = &assignment.step_name;
        let talk = self.talks.get(step_name);
        let offered_session = &assignment.run.agent_session;
        let own_session = talk.map(|talk| talk.session.clone());
        prop_assert_eq!(offered_session, &own_session);
        let is_held_twice = offered_session.is_some()
            && self.at_work.iter().any(|work| {
                work.assignment.run.agent_session == *offered_session
            });
        prop_assert!(!is_held_twice);

        let Some(follow_up) = assignment.follow_up else {
            prop_assert!(talk.is_none());
            return Ok(());
        };
        prop_assert_eq!(self.last_computers.get(step_name), Some(&computer));
        let answered_messages = follow_up.answered_user_messages;
        if let Some(talk) = talk {
            prop_assert_eq!(talk.computer, computer);
            prop_assert_eq!(answered_messages, talk.heard_messages);
        }
        let chat = assignment.run.chat.iter();
        let read_messages = chat.filter(|message| {
            let steps = &assignment.run.steps;
            message.read_at.is_some()
                && is_message_for(message, step_name, steps)
        });
        prop_assert!(answered_messages <= read_messages.count());
        Ok(())
    }

    async fn go_on(&mut self, position: usize) {
        let position = position % self.at_work.len();
        let work = self.at_work[position].clone();
        let step_name = work.assignment.step_name.clone();
        match work.stage {
            WorkStage::Claimed => {
                let status = StepStatus::Running;
                let running =
                    RunEvent::StepStatusChanged { step_name, status };
                self.report(work.computer, vec![running]).await;
                self.at_work[position].stage = WorkStage::Begun;
            }
            WorkStage::Begun => {
                self.open_talk(&work).await;
                self.at_work[position].stage = WorkStage::Talking;
            }
            WorkStage::Talking => {
                let talk = &self.talks[&step_name];
                let written_messages =
                    count_messages_for(&self.written_to, &step_name);
                if talk.heard_messages < written_messages {
                    let session = talk.session.clone();
                    self.report_talk(&work, session, written_messages).await;
                } else {
                    self.at_work.remove(position);
                    self.finish(&work).await;
                }
            }
        }
    }

    async fn open_talk(&mut self, work: &StepAtWork) {
        let assignment = &work.assignment;
        let follow_up = assignment.follow_up;
        let resumed = follow_up.and(assignment.run.agent_session.clone());
        if let Some(session) = resumed {
            let written_messages =
                count_messages_for(&self.written_to, &assignment.step_name);
            self.report_talk(work, session, written_messages).await;
            return;
        }
        self.opened_sessions += 1;
        let session = format!("session-{}", self.opened_sessions);
        let heard_messages = follow_up.map_or_else(
            || count_messages_for(&self.written_to, &assignment.step_name),
            |follow_up| follow_up.answered_user_messages,
        );
        self.report_talk(work, session, heard_messages).await;
    }

    async fn report_talk(
        &mut self,
        work: &StepAtWork,
        session: String,
        heard_messages: usize,
    ) {
        let step_name = &work.assignment.step_name;
        let events = vec![
            RunEvent::SessionStarted {
                session: session.clone(),
                step_name: Some(step_name.clone()),
            },
            RunEvent::MessagesRead {
                count: heard_messages,
                step_name: Some(step_name.clone()),
            },
        ];
        self.report(work.computer, events).await;
        let talk = Talk {
            session,
            computer: work.computer,
            heard_messages,
        };
        self.talks.insert(step_name.clone(), talk);
    }

    async fn finish(&mut self, work: &StepAtWork) {
        let outcome = self.choose_outcome(&work.assignment.step_name);
        let runner = &self.started.runners[work.computer];
        let finished =
            finish_claimed_step(self.test, runner, &work.assignment, outcome)
                .await;
        assert_eq!(finished.status, StatusCode::OK, "{finished:?}");
        self.show(finished.json());
    }

    fn choose_outcome(&self, step_name: &str) -> Option<&'static str> {
        let ended_rounds = &find_step(&self.run, step_name).earlier_rounds;
        let outcome = if ended_rounds.len() < REPEATED_ROUNDS as usize {
            CHANGES_OUTCOME
        } else {
            APPROVED_OUTCOME
        };
        (step_name == REVIEW_STEP).then_some(outcome)
    }

    async fn fail(&mut self, position: usize) {
        let work = self.at_work[position % self.at_work.len()].clone();
        let failure = RunFailure {
            step_name: work.assignment.step_name,
            runner: None,
            reason: FAILURE_REASON.to_owned(),
            retry_runs_on_same_runner: true,
        };
        let failing = vec![RunEvent::Failed { failure }];
        self.report(work.computer, failing).await;
        self.at_work.clear();
    }

    async fn stop(&mut self) {
        let account = &self.started.account;
        let stopped = cancel_run(self.test, account, &self.run).await;
        assert_eq!(stopped.status, StatusCode::OK, "{stopped:?}");
        self.show(stopped.json());
        self.at_work.clear();
    }

    async fn write(&mut self, reader: Option<usize>) {
        let owner = &self.started.account.owner;
        let steps = &self.run.steps;
        let for_step =
            reader.map(|position| steps[position % steps.len()].name.clone());
        let message = ChatMessage {
            for_step: for_step.clone(),
            ..person_message(self.test, self.written_to.len())
        };
        let run = send_message(self.test, owner, &self.run, message).await;
        self.show(run);
        self.written_to.push(for_step);
    }

    async fn report(&mut self, computer: usize, events: Vec<RunEvent>) {
        let runner = &self.started.runners[computer];
        let (status, run) =
            post_events(self.test, runner, &self.run, events).await;
        assert_eq!(status, StatusCode::OK);
        self.show(run.expect("the events are accepted"));
    }

    fn show(&mut self, run: Run) {
        for (earlier, step) in self.run.steps.iter().zip(&run.steps) {
            if step.earlier_rounds.len() > earlier.earlier_rounds.len() {
                self.talks.remove(&step.name);
            }
        }
        self.run = run;
    }
}
