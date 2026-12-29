use std::sync::Arc;

use chrono::Utc;
use orchestration_api::work::RunEvent;
use orchestration_core::identifiers::RunId;
use orchestration_hub::agent_event::AgentEvent;
use orchestration_hub::agent_log::{
    describe_agent_event_log_lines, describe_agent_log_lines,
};
use orchestration_hub::agent_output::AgentOutputReader;
use tokio::sync::mpsc::UnboundedReceiver;

use crate::agent_transcript::AgentTranscript;
use crate::file_change_recording::{FilesOfCalls, attach_file_diffs};
use crate::file_opening::open_requested_files;
use crate::line_events::describe_relayed_events;
use crate::picture_saving::save_shown_pictures;
use crate::run_events::{message_delivered, post_run_events};
use crate::runner_server::{RunnerServer, ServerError};
use crate::task_files::TaskFiles;
use crate::user_message_watch::NewUserMessages;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RelayEnding {
    OutputEnded(AgentTranscript),
    Cancelled,
    NewUserMessages(AgentTranscript),
}

#[derive(Debug)]
pub struct RelayedOutput {
    reader: AgentOutputReader,
    pub(crate) transcript: AgentTranscript,
    has_ended_turn: bool,
    resumes_session: bool,
    task_files: Option<Arc<TaskFiles>>,
    files_of_calls: FilesOfCalls,
}

impl RelayedOutput {
    #[must_use]
    pub fn new(reader: AgentOutputReader, answered_messages: usize) -> Self {
        Self {
            reader,
            transcript: AgentTranscript {
                answered_messages,
                ..AgentTranscript::default()
            },
            has_ended_turn: false,
            resumes_session: false,
            task_files: None,
            files_of_calls: FilesOfCalls::new(),
        }
    }

    pub(crate) fn working_on(self, task_files: Arc<TaskFiles>) -> Self {
        Self {
            task_files: Some(task_files),
            ..self
        }
    }

    pub(crate) fn resuming_session(self) -> Self {
        Self {
            resumes_session: true,
            ..self
        }
    }

    pub(crate) fn having_answered(self, answered_messages: usize) -> Self {
        let transcript = AgentTranscript {
            answered_messages,
            ..self.transcript
        };
        Self { transcript, ..self }
    }

    pub(crate) fn can_stop_for_new_messages(&self) -> bool {
        self.transcript.session.is_some() && !self.has_ended_turn
    }
}

pub async fn relay_agent_output<S: RunnerServer>(
    server: &S,
    run_id: RunId,
    step_name: &str,
    relayed: RelayedOutput,
    output_lines: &mut UnboundedReceiver<String>,
    cancellation: impl Future<Output = ()>,
    new_user_messages: impl Future<Output = NewUserMessages>,
) -> Result<RelayEnding, ServerError> {
    tokio::pin!(cancellation);
    tokio::pin!(new_user_messages);
    let mut relayed = relayed;

    loop {
        let can_stop_for_new_messages = relayed.can_stop_for_new_messages();
        let next_line = tokio::select! {
            biased;
            () = &mut cancellation => return Ok(RelayEnding::Cancelled),
            _ = &mut new_user_messages, if can_stop_for_new_messages => {
                return stop_for_new_messages(
                    server, run_id, step_name, relayed,
                )
                .await;
            }
            next_line = output_lines.recv() => next_line,
        };
        let Some(line) = next_line else {
            let transcript =
                relay_end_of_output(server, run_id, step_name, relayed)
                    .await?;
            return Ok(RelayEnding::OutputEnded(transcript));
        };

        relayed =
            relay_line(server, run_id, step_name, relayed, &line).await?;
    }
}

pub(crate) async fn stop_for_new_messages<S: RunnerServer>(
    server: &S,
    run_id: RunId,
    step_name: &str,
    relayed: RelayedOutput,
) -> Result<RelayEnding, ServerError> {
    let transcript =
        relay_end_of_output(server, run_id, step_name, relayed).await?;
    let delivered = message_delivered(Utc::now());
    post_run_events(server, run_id, vec![delivered]).await?;
    Ok(RelayEnding::NewUserMessages(transcript))
}

pub(crate) async fn relay_line<S: RunnerServer>(
    server: &S,
    run_id: RunId,
    step_name: &str,
    relayed: RelayedOutput,
    line: &str,
) -> Result<RelayedOutput, ServerError> {
    let (reader, read_events) = relayed.reader.read_line(line);
    let mut files_of_calls = relayed.files_of_calls;
    let agent_events = match &relayed.task_files {
        Some(task_files) => {
            let events =
                open_requested_files(server, task_files, read_events).await;
            attach_file_diffs(task_files, &mut files_of_calls, events).await
        }
        None => read_events,
    };
    let agent_events = save_shown_pictures(server, run_id, agent_events).await;
    let agent_log_lines = describe_agent_log_lines(line, &agent_events);
    let mut run_events = describe_relayed_events(
        step_name,
        agent_log_lines,
        &agent_events,
        relayed.transcript.answered_messages,
        Utc::now(),
    );
    let transcript = relayed.transcript.record(&agent_events);
    let is_unopened = relayed.resumes_session && transcript.session.is_none();
    if is_unopened {
        run_events.retain(|event| !is_chat_message(event));
    }
    post_run_events(server, run_id, run_events).await?;

    let has_ended_turn =
        relayed.has_ended_turn || reports_turn_end(&agent_events);
    Ok(RelayedOutput {
        reader,
        transcript,
        has_ended_turn,
        resumes_session: relayed.resumes_session,
        task_files: relayed.task_files,
        files_of_calls,
    })
}

async fn relay_end_of_output<S: RunnerServer>(
    server: &S,
    run_id: RunId,
    step_name: &str,
    relayed: RelayedOutput,
) -> Result<AgentTranscript, ServerError> {
    let read_events = relayed.reader.read_end_of_output();
    let agent_events = match &relayed.task_files {
        Some(task_files) => {
            open_requested_files(server, task_files, read_events).await
        }
        None => read_events,
    };
    if agent_events.is_empty() {
        return Ok(relayed.transcript);
    }

    let agent_log_lines = describe_agent_event_log_lines(&agent_events);
    let run_events = describe_relayed_events(
        step_name,
        agent_log_lines,
        &agent_events,
        relayed.transcript.answered_messages,
        Utc::now(),
    );
    post_run_events(server, run_id, run_events).await?;
    Ok(relayed.transcript.record(&agent_events))
}

fn is_chat_message(event: &RunEvent) -> bool {
    matches!(event, RunEvent::ChatAppended { .. })
}

fn reports_turn_end(agent_events: &[AgentEvent]) -> bool {
    agent_events.iter().any(|agent_event| {
        matches!(agent_event, AgentEvent::Finished | AgentEvent::Failed(_))
    })
}
