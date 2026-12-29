use std::sync::Arc;

use chrono::Utc;
use orchestration_api::work::{
    RunEvent, RunEventsRequest, SendChatMessageRequest,
};
use orchestration_core::identifiers::{RunId, TaskId};
use orchestration_core::run::{ChatAuthor, ChatMessage};
use orchestration_node::node_error::NodeError;
use orchestration_node::server_client::ServerClient;
use orchestration_security::identity::DeviceIdentity;
use proptest::prelude::*;
use uuid::Uuid;

#[derive(Clone, Debug)]
pub enum Action {
    SendMessage(String),
    StartTask,
    RetryRun,
    ReportWork { is_numbered: bool },
    ListTasks,
    DeleteTask,
}

impl Action {
    pub fn may_be_repeated(&self) -> bool {
        match self {
            Self::SendMessage(_) | Self::StartTask | Self::RetryRun => false,
            Self::ReportWork { is_numbered } => *is_numbered,
            Self::ListTasks | Self::DeleteTask => true,
        }
    }

    pub async fn carry_out(
        &self,
        client: &ServerClient,
        identity: &Arc<DeviceIdentity>,
    ) -> Result<(), NodeError> {
        let run_id = RunId(Uuid::new_v4());
        let task_id = TaskId(Uuid::new_v4());
        let client = client.signed(identity);
        match self {
            Self::SendMessage(text) => {
                let request = SendChatMessageRequest {
                    message: write_message(text),
                };
                client.send_chat_message(run_id, &request).await
            }
            Self::StartTask => client.start_task(task_id).await.map(|_| ()),
            Self::RetryRun => client.retry_run(run_id).await,
            Self::ReportWork { is_numbered } => {
                let request = RunEventsRequest {
                    batch_id: is_numbered.then(Uuid::new_v4),
                    events: vec![RunEvent::Finished],
                };
                client.send_run_events(run_id, &request).await
            }
            Self::ListTasks => client.list_tasks().await.map(|_| ()),
            Self::DeleteTask => client.delete_task(task_id).await,
        }
    }
}

fn write_message(text: &str) -> ChatMessage {
    ChatMessage {
        at: Utc::now(),
        author: ChatAuthor::You,
        text: text.to_owned(),
        is_error: false,
        waiting_to_send: false,
        choice: None,
        read_at: None,
    }
}

pub fn any_action() -> impl Strategy<Value = Action> {
    prop_oneof![
        "\\PC{0,40}".prop_map(Action::SendMessage),
        Just(Action::StartTask),
        Just(Action::RetryRun),
        any::<bool>()
            .prop_map(|is_numbered| Action::ReportWork { is_numbered }),
        Just(Action::ListTasks),
        Just(Action::DeleteTask),
    ]
}
