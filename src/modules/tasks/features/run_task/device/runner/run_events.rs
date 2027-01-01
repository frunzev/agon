use agon_shared::ids::{RunId, generate_uuid};
use chrono::{DateTime, Utc};

use super::runner_server::{RunnerServer, ServerError};
use crate::tasks::shared::{
    ChatAuthor, ChatMessage, MOST_EVENTS_AT_ONCE, RunEvent, RunEventsRequest,
    StepStatus,
};

const MESSAGE_DELIVERED_NOTE: &str = "Message delivered to the agent";

pub async fn post_run_events<S: RunnerServer>(
    server: &S,
    run_id: RunId,
    events: Vec<RunEvent>,
) -> Result<(), ServerError> {
    for part in events.chunks(MOST_EVENTS_AT_ONCE) {
        let request = RunEventsRequest {
            batch_id: Some(generate_uuid()),
            events: part.to_vec(),
        };
        server.post_run_events(run_id, &request).await?;
    }
    Ok(())
}

pub fn step_status_changed(step_name: &str, status: StepStatus) -> RunEvent {
    RunEvent::StepStatusChanged {
        step_name: step_name.to_string(),
        status,
    }
}

pub fn message_delivered(at: DateTime<Utc>) -> RunEvent {
    chat_appended(ChatAuthor::Tool, MESSAGE_DELIVERED_NOTE, at)
}

pub async fn post_delivery<S: RunnerServer>(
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

pub fn messages_read(step_name: &str, count: usize) -> RunEvent {
    RunEvent::MessagesRead {
        count,
        step_name: Some(step_name.to_owned()),
    }
}

#[must_use]
pub fn chat_appended(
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
            for_step: None,
            read_at: None,
            proof: None,
        },
    }
}
