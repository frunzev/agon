use chrono::{DateTime, Utc};
use orchestration_api::work::{RunEvent, RunEventsRequest};
use orchestration_core::identifiers::{RunId, generate_uuid};
use orchestration_core::run::{ChatAuthor, ChatMessage, StepStatus};

use crate::runner_server::{RunnerServer, ServerError};

const MESSAGE_DELIVERED_NOTE: &str = "Message delivered to the agent";

pub(crate) async fn post_run_events<S: RunnerServer>(
    server: &S,
    run_id: RunId,
    events: Vec<RunEvent>,
) -> Result<(), ServerError> {
    let request = RunEventsRequest {
        batch_id: Some(generate_uuid()),
        events,
    };
    server.post_run_events(run_id, &request).await
}

pub(crate) fn step_status_changed(
    step_name: &str,
    status: StepStatus,
) -> RunEvent {
    RunEvent::StepStatusChanged {
        step_name: step_name.to_string(),
        status,
    }
}

pub(crate) fn message_delivered(at: DateTime<Utc>) -> RunEvent {
    chat_appended(ChatAuthor::Tool, MESSAGE_DELIVERED_NOTE, at)
}

pub(crate) async fn post_delivery<S: RunnerServer>(
    server: &S,
    run_id: RunId,
    step_name: &str,
    delivered_messages: usize,
) -> Result<(), ServerError> {
    let events = vec![
        message_delivered(Utc::now()),
        messages_read(step_name, delivered_messages),
    ];
    post_run_events(server, run_id, events).await
}

pub(crate) fn messages_read(step_name: &str, count: usize) -> RunEvent {
    RunEvent::MessagesRead {
        count,
        step_name: Some(step_name.to_owned()),
    }
}

pub(crate) fn chat_appended(
    author: ChatAuthor,
    text: &str,
    at: DateTime<Utc>,
) -> RunEvent {
    RunEvent::ChatAppended {
        message: ChatMessage {
            at,
            author,
            text: text.to_string(),
            is_error: false,
            waiting_to_send: false,
            choice: None,
            read_at: None,
        },
    }
}
