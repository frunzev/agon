use orchestration_core::agent_choice::AgentChoice;
use orchestration_core::run::ChatMessage;

use crate::branch_pusher::BranchPusher;
use crate::run_context::RunContext;
use crate::runner_log::log_user_message_check_failure;
use crate::runner_server::RunnerServer;
use crate::steady_interval::steady_interval;

const MESSAGE_SEPARATOR: &str = "\n\n";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewUserMessages {
    pub prompt: String,
    pub answered_messages: usize,
    pub choice: Option<AgentChoice>,
}

#[must_use]
pub fn collect_new_user_messages(
    user_messages: &[ChatMessage],
    answered_messages: usize,
) -> Option<NewUserMessages> {
    let unanswered =
        user_messages.get(answered_messages..).unwrap_or_default();
    let mut spoken_texts = Vec::new();
    let mut latest_choice = None;
    for user_message in unanswered {
        if !user_message.text.trim().is_empty() {
            spoken_texts.push(user_message.text.as_str());
        }
        latest_choice = user_message.choice.as_ref().or(latest_choice);
    }
    if spoken_texts.is_empty() {
        return None;
    }

    Some(NewUserMessages {
        prompt: spoken_texts.join(MESSAGE_SEPARATOR),
        answered_messages: user_messages.len(),
        choice: latest_choice.cloned(),
    })
}

pub(crate) async fn wait_for_new_user_messages<
    S: RunnerServer,
    P: BranchPusher,
>(
    context: &RunContext<S, P>,
    answered_messages: usize,
) -> NewUserMessages {
    let step = &context.step_in_work;
    let mut timer = steady_interval(context.cancellation_check_interval);
    loop {
        timer.tick().await;
        match context.server.read_user_messages(step).await {
            Ok(held_step_messages) => {
                let new_messages = collect_new_user_messages(
                    &held_step_messages.unwrap_or_default(),
                    answered_messages,
                );
                if let Some(new_messages) = new_messages {
                    return new_messages;
                }
            }
            Err(problem) => {
                log_user_message_check_failure(step.run_id, &problem);
            }
        }
    }
}
