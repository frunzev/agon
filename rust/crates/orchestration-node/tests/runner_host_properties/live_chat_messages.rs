use orchestration_node::live_link_messages::ClientMessage;
use uuid::Uuid;

pub fn unique_text(generated: &str) -> String {
    format!("{} {generated}", Uuid::new_v4())
}

pub fn chat(text: &str) -> ClientMessage {
    ClientMessage::Chat {
        text: text.to_owned(),
    }
}
