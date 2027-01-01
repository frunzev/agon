use super::assignment_prompt::UNREAD_MESSAGES_HEADING;
use crate::tasks::shared::{ChatAuthor, ChatMessage};

const CONVERSATION_HEADING: &str = "## The conversation so far\n\
    An agent worked on this before you. What the person asked for may be \
    done already, so look at the work before you do it again.";
const PERSON_LABEL: &str = "The person: ";
const AGENT_LABEL: &str = "The agent: ";
const CUT_MARK: &str = " … (the rest of this message is left out)";
const OLDER_TEXT_LEFT_OUT: &str = "(Older messages are left out here.)";
const SECTION_SEPARATOR: &str = "\n\n";
const LONGEST_RETOLD_CONVERSATION: usize = 60_000;

#[must_use]
pub fn retell_conversation(
    chat: &[ChatMessage],
    answered_messages: usize,
) -> Option<String> {
    let mut retold_messages = Vec::new();
    let mut room_left = LONGEST_RETOLD_CONVERSATION;
    for message in list_answered_messages(chat, answered_messages) {
        let Some(retold_message) = retell_message(message) else {
            continue;
        };
        if retold_message.len() > room_left {
            retold_messages.push(cut_message(&retold_message, room_left));
            retold_messages.push(OLDER_TEXT_LEFT_OUT.to_owned());
            break;
        }
        room_left -= retold_message.len();
        retold_messages.push(retold_message);
    }
    if retold_messages.is_empty() {
        return None;
    }

    retold_messages.push(CONVERSATION_HEADING.to_owned());
    retold_messages.reverse();
    Some(retold_messages.join(SECTION_SEPARATOR))
}

pub(crate) fn add_new_messages(
    retold_conversation: &str,
    new_messages: &str,
) -> String {
    let sections =
        [retold_conversation, UNREAD_MESSAGES_HEADING, new_messages];
    sections.join(SECTION_SEPARATOR)
}

fn cut_message(retold_message: &str, room_left: usize) -> String {
    let start =
        &retold_message[..retold_message.floor_char_boundary(room_left)];
    format!("{start}{CUT_MARK}")
}

fn list_answered_messages(
    chat: &[ChatMessage],
    answered_messages: usize,
) -> impl Iterator<Item = &ChatMessage> {
    let person_message_count = count_person_messages(chat);
    let mut unanswered_messages =
        person_message_count.saturating_sub(answered_messages);
    chat.iter().rev().skip_while(move |message| {
        if unanswered_messages == 0 {
            return false;
        }
        if message.author == ChatAuthor::You {
            unanswered_messages -= 1;
        }
        true
    })
}

fn count_person_messages(chat: &[ChatMessage]) -> usize {
    chat.iter()
        .filter(|message| message.author == ChatAuthor::You)
        .count()
}

fn retell_message(message: &ChatMessage) -> Option<String> {
    let label = match message.author {
        ChatAuthor::You => PERSON_LABEL,
        ChatAuthor::Agent => AGENT_LABEL,
        ChatAuthor::Tool => return None,
    };
    Some(format!("{label}{}", message.text))
}
