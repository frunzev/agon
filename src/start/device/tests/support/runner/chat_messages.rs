use agon_modules::tasks::{ChatAuthor, ChatMessage};
use chrono::DateTime;
use proptest::prelude::*;

pub fn any_chat_author() -> impl Strategy<Value = ChatAuthor> {
    prop_oneof![
        Just(ChatAuthor::You),
        Just(ChatAuthor::Agent),
        Just(ChatAuthor::Tool),
    ]
}

pub fn chat_message_by(author: ChatAuthor, text: &str) -> ChatMessage {
    ChatMessage {
        at: DateTime::UNIX_EPOCH,
        author,
        text: text.to_owned(),
        is_error: false,
        waiting_to_send: false,
        choice: None,
        for_step: None,
        read_at: None,
        proof: None,
    }
}
