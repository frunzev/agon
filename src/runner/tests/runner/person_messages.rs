use orchestration_api::work::RunEvent;
use orchestration_core::agent_choice::AgentChoice;
use orchestration_core::run::{ChatAuthor, ChatMessage};

use crate::chat_messages::chat_message_by;
use crate::event_queries::{asked_questions, has_logged};

#[derive(Clone, Debug)]
enum MessageTiming {
    FromTheStart,
    OnceLogged(String),
    OnePerQuestion,
}

#[derive(Clone, Debug)]
pub struct PersonMessages {
    messages: Vec<ChatMessage>,
    timing: MessageTiming,
}

impl PersonMessages {
    pub fn saying(texts: &[&str]) -> Self {
        let mut messages = Vec::new();
        for text in texts {
            messages.push(chat_message_by(ChatAuthor::You, text));
        }
        Self {
            messages,
            timing: MessageTiming::FromTheStart,
        }
    }

    pub fn once_logged(self, log_text: &str) -> Self {
        Self {
            timing: MessageTiming::OnceLogged(log_text.to_owned()),
            ..self
        }
    }

    pub fn one_per_question(self) -> Self {
        Self {
            timing: MessageTiming::OnePerQuestion,
            ..self
        }
    }

    pub fn choosing(self, choice: &AgentChoice) -> Self {
        let mut messages = Vec::new();
        for message in self.messages {
            messages.push(ChatMessage {
                choice: Some(choice.clone()),
                ..message
            });
        }
        Self { messages, ..self }
    }

    pub fn shown_after(&self, events: &[RunEvent]) -> Vec<ChatMessage> {
        let shown_count = match &self.timing {
            MessageTiming::OnceLogged(log_text)
                if !has_logged(events, log_text) =>
            {
                0
            }
            MessageTiming::OnePerQuestion => asked_questions(events).len(),
            MessageTiming::FromTheStart | MessageTiming::OnceLogged(_) => {
                self.messages.len()
            }
        };
        self.messages.iter().take(shown_count).cloned().collect()
    }
}
