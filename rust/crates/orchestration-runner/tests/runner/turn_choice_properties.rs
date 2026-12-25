use orchestration_api::work::FollowUp;
use orchestration_core::agent_catalog::{AGENT_CATALOG, find_agent_offer};
use orchestration_core::agent_choice::AgentChoice;
use orchestration_core::run::{ChatAuthor, ChatMessage};
use orchestration_core::task::TaskDoer;
use orchestration_runner::step_plan::plan_assigned_step;
use orchestration_runner::user_message_watch::collect_new_user_messages;
use proptest::collection::vec;
use proptest::option;
use proptest::prelude::*;
use proptest::sample::select;

use crate::assignments::{assignment_for, task_for};
use crate::chat_messages::chat_message_by;
use crate::executor_support::RUN_NUMBER;
use crate::support::to_case_error;

fn any_choice() -> impl Strategy<Value = AgentChoice> {
    let mut choices = Vec::new();
    for offer in AGENT_CATALOG {
        choices.push(AgentChoice::plain(offer.agent));
        for model in offer.models {
            choices.push(AgentChoice {
                model: Some(model.identifier.to_owned()),
                ..AgentChoice::plain(offer.agent)
            });
        }
        for effort in offer.efforts {
            choices.push(AgentChoice {
                effort: Some(effort.value),
                ..AgentChoice::plain(offer.agent)
            });
        }
    }
    select(choices)
}

fn person_message_with(choice: Option<AgentChoice>) -> ChatMessage {
    ChatMessage {
        choice,
        ..chat_message_by(ChatAuthor::You, "go on")
    }
}

proptest! {
    #[test]
    fn test_collect_new_user_messages_property_hands_over_the_last_choice(
        choices in vec(option::of(any_choice()), 1..5),
    ) {
        let mut chat = Vec::new();
        for choice in &choices {
            chat.push(person_message_with(choice.clone()));
        }

        let collected = collect_new_user_messages(&chat, 0);

        let latest = choices.into_iter().flatten().next_back();
        let handed_over = collected.and_then(|messages| messages.choice);
        prop_assert_eq!(handed_over, latest);
    }

    #[test]
    fn test_plan_assigned_step_property_carries_the_choice_of_the_task(
        choice in any_choice(),
        is_follow_up in any::<bool>(),
    ) {
        let doer = TaskDoer::OneAgent(choice.clone());
        let task = task_for(RUN_NUMBER, "Fix it", doer);
        let mut assignment =
            assignment_for(task, None, Vec::new(), RUN_NUMBER)
                .map_err(to_case_error)?;
        assignment.follow_up = is_follow_up
            .then_some(FollowUp { answered_user_messages: 0 });

        let step = plan_assigned_step(&assignment).map_err(to_case_error)?;

        prop_assert_eq!(step.choice, choice);
    }

    #[test]
    fn test_plan_assigned_step_property_restarts_with_the_latest_choice(
        first in any_choice(),
        position in any::<prop::sample::Index>(),
    ) {
        let models = find_agent_offer(first.agent).models;
        let latest = AgentChoice {
            model: Some(position.get(models).identifier.to_owned()),
            ..AgentChoice::plain(first.agent)
        };
        let task = task_for(RUN_NUMBER, "Fix it", TaskDoer::OneAgent(first));
        let mut assignment =
            assignment_for(task, None, Vec::new(), RUN_NUMBER)
                .map_err(to_case_error)?;
        assignment.run.chat =
            vec![person_message_with(Some(latest.clone()))];

        let step = plan_assigned_step(&assignment).map_err(to_case_error)?;

        prop_assert_eq!(step.choice, latest);
    }
}
