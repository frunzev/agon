use agon_shared::encryption::{ItemProof, SignedItem};
use agon_shared::ids::RunId;
use chrono::Utc;
use serde::Serialize;
use uuid::Uuid;

use super::run::{ChatAuthor, ChatMessage};
use crate::agents::AgentChoice;

#[derive(Clone, Copy, Debug)]
pub struct SentMessage<'message> {
    pub run_id: RunId,
    pub message: &'message ChatMessage,
}

#[derive(Debug, Serialize)]
pub struct MessageStatement<'message> {
    text: &'message str,
    choice: Option<&'message AgentChoice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    for_step: Option<&'message str>,
}

impl<'message> SignedItem for SentMessage<'message> {
    type Statement = MessageStatement<'message>;

    const DOMAIN: &'static str = "orchestration-chat-message-v1";

    fn id(&self) -> Uuid {
        self.run_id.0
    }

    fn statement(&self) -> MessageStatement<'message> {
        MessageStatement {
            text: &self.message.text,
            choice: self.message.choice.as_ref(),
            for_step: self.message.for_step.as_deref(),
        }
    }

    fn proof(&self) -> Option<&ItemProof> {
        self.message.proof.as_ref()
    }
}

#[must_use]
pub fn write_message(
    text: String,
    choice: Option<AgentChoice>,
) -> ChatMessage {
    ChatMessage {
        at: Utc::now(),
        author: ChatAuthor::You,
        text,
        is_error: false,
        waiting_to_send: false,
        choice,
        for_step: None,
        read_at: None,
        proof: None,
    }
}
