use crate::agent_invocation::{AgentEnding, invoke_agent};
use crate::assignment_prompt::SECTION_SEPARATOR;
use crate::branch_pusher::BranchPusher;
use crate::lost_conversation::add_new_messages;
use crate::run_context::RunContext;
use crate::run_error::RunError;
use crate::runner_server::RunnerServer;
use crate::step_opening::StepOpening;
use crate::step_outcome::{OUTCOME_REMINDER, read_step_outcome};
use crate::step_plan::StepPlan;
use crate::user_message_watch::{NewUserMessages, collect_new_user_messages};
use orchestration_core::turn_choice::choose_turn_choice;

pub(crate) async fn answer_user_messages<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
    step: &StepPlan,
    opening: &StepOpening,
    first_ending: AgentEnding,
) -> Result<AgentEnding, RunError> {
    let mut ending = first_ending;
    let mut messages_at_last_reminder = None;
    let mut untold_sections = opening.list_untold_sections();

    while let AgentEnding::Succeeded(transcript) = &ending {
        let server = context.server.as_ref();
        let held_step_messages =
            server.read_user_messages(&context.step_in_work).await?;
        let Some(user_messages) = held_step_messages else {
            return Ok(AgentEnding::Cancelled);
        };
        let answered_messages = transcript.answered_messages;
        let lacks_outcome = read_step_outcome(step, transcript).is_err();
        let can_be_reminded = transcript.session.is_some()
            && messages_at_last_reminder != Some(answered_messages);
        let new_messages =
            collect_new_user_messages(&user_messages, answered_messages);
        let new_messages = match new_messages {
            Some(new_messages) => new_messages,
            None if lacks_outcome && can_be_reminded => {
                messages_at_last_reminder = Some(answered_messages);
                remind_of_outcome(answered_messages)
            }
            None => break,
        };

        let chat_of_step = user_messages
            .get(step.messages_of_earlier_steps..)
            .unwrap_or_default();
        let turn = StepPlan {
            choice: choose_turn_choice(&step.choice, chat_of_step),
            ..step.clone()
        };
        let mut turn_sections = vec![new_messages.prompt.clone()];
        turn_sections.append(&mut untold_sections);
        let resumed_ending = invoke_agent(
            context,
            &turn,
            &turn_sections.join(SECTION_SEPARATOR),
            transcript.session.as_deref(),
            new_messages.answered_messages,
        )
        .await?;
        let reply = match (resumed_ending, opening) {
            (
                AgentEnding::NeverStarted(_),
                StepOpening::ResumedSession {
                    retold_conversation,
                    ..
                },
            ) => {
                let prompt = add_new_messages(
                    retold_conversation,
                    &new_messages.prompt,
                );
                let answered_messages = new_messages.answered_messages;
                invoke_agent(context, &turn, &prompt, None, answered_messages)
                    .await?
            }
            (resumed_ending, _) => resumed_ending,
        };
        ending = match reply {
            AgentEnding::Succeeded(reply) => {
                AgentEnding::Succeeded(transcript.clone().continue_with(reply))
            }
            unfinished => unfinished,
        };
    }

    Ok(ending)
}

fn remind_of_outcome(answered_messages: usize) -> NewUserMessages {
    NewUserMessages {
        prompt: OUTCOME_REMINDER.to_owned(),
        answered_messages,
        choice: None,
    }
}
