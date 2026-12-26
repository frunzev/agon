use crate::agent_invocation::{AgentEnding, invoke_agent};
use crate::branch_pusher::BranchPusher;
use crate::lost_conversation::add_new_messages;
use crate::run_context::RunContext;
use crate::run_error::RunError;
use crate::runner_server::RunnerServer;
use crate::step_opening::StepOpening;
use crate::step_plan::StepPlan;
use crate::user_message_watch::collect_new_user_messages;
use orchestration_core::turn_choice::choose_turn_choice;

pub(crate) async fn answer_user_messages<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
    step: &StepPlan,
    opening: &StepOpening,
    first_ending: AgentEnding,
) -> Result<AgentEnding, RunError> {
    let mut ending = first_ending;

    while let AgentEnding::Succeeded(transcript) = &ending {
        let server = context.server.as_ref();
        let user_messages = server.read_user_messages(context.run_id).await?;
        let new_messages = collect_new_user_messages(
            &user_messages,
            transcript.answered_messages,
        );
        let Some(new_messages) = new_messages else {
            break;
        };

        let chat_of_step = user_messages
            .get(step.messages_of_earlier_steps..)
            .unwrap_or_default();
        let turn = StepPlan {
            choice: choose_turn_choice(&step.choice, chat_of_step),
            ..step.clone()
        };
        let resumed_ending = invoke_agent(
            context,
            &turn,
            &new_messages.prompt,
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
