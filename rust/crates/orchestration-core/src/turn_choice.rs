use crate::agent_choice::AgentChoice;
use crate::run::{ChatAuthor, ChatMessage};

#[must_use]
pub fn choose_turn_choice(
    step_choice: &AgentChoice,
    chat: &[ChatMessage],
) -> AgentChoice {
    let mut turn_choice = step_choice;
    for message in chat {
        if message.author != ChatAuthor::You {
            continue;
        }
        if let Some(choice) = &message.choice
            && choice.has_same_subscription(step_choice)
        {
            turn_choice = choice;
        }
    }
    turn_choice.clone()
}
