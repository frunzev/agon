use orchestration_core::agent_choice::AgentChoice;
use orchestration_core::agent_kind_label::describe_agent_kind;
use orchestration_core::agent_place::AgentPlace;
use orchestration_core::agent_subscription::{
    ExtraSubscription, ExtraSubscriptionNumber, describe_subscription,
};
use orchestration_core::run::ChatAuthor;
use orchestration_core::runner_agents::{AgentLoginState, RunnerAgent};
use orchestration_core::turn_choice::choose_turn_choice;
use proptest::option;
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::core_rules_properties::agent_choice_strategies::{
    any_subscription_number, message_choosing, offered_choice,
};
use crate::entity_strategies::agent_kind;

const LOWEST_EXTRA_NUMBER: u32 = 2;
const SUBSCRIPTION_FIELD: &str = "subscription";

fn any_subscription() -> impl Strategy<Value = ExtraSubscription> {
    (agent_kind(), any_subscription_number())
        .prop_map(|(agent, number)| ExtraSubscription { agent, number })
}

proptest! {
    #[test]
    fn test_try_from_property_only_two_and_up_is_one_more_subscription(
        number in prop_oneof![0_u32..5, any::<u32>()],
    ) {
        let is_extra = number >= LOWEST_EXTRA_NUMBER;

        let converted = ExtraSubscriptionNumber::try_from(number);
        let read: Result<ExtraSubscriptionNumber, _> =
            serde_json::from_value(json!(number));

        prop_assert_eq!(converted.is_ok(), is_extra);
        prop_assert_eq!(read.is_ok(), is_extra);
        if let Ok(converted) = converted {
            prop_assert_eq!(u32::from(converted), number);
        }
    }

    #[test]
    fn test_from_label_property_reads_back_every_label(
        subscription in any_subscription(),
    ) {
        let label = subscription.label();

        prop_assert_eq!(
            ExtraSubscription::from_label(&label),
            Some(subscription)
        );
    }

    #[test]
    fn test_from_label_property_takes_no_other_text(
        text in "(codex|claude-code|gemini-cli|[a-z]{0,6})[-+ ]?[0-9]{0,4}",
    ) {
        if let Some(subscription) = ExtraSubscription::from_label(&text) {
            prop_assert_eq!(subscription.label(), text);
        }
    }

    #[test]
    fn test_describe_subscription_property_the_first_keeps_its_plain_name(
        first in any_subscription(),
        second in any_subscription(),
    ) {
        let agent = first.agent;
        let first_name = describe_subscription(agent, Some(first.number));
        let second_name =
            describe_subscription(second.agent, Some(second.number));

        let plain_name = describe_subscription(agent, None);
        prop_assert_eq!(&plain_name, describe_agent_kind(agent));
        prop_assert!(first_name.starts_with(&plain_name));
        prop_assert_ne!(&first_name, &plain_name);
        prop_assert_eq!(first_name == second_name, first == second);
    }

    #[test]
    fn test_agent_choice_property_only_one_more_subscription_is_written(
        choice in offered_choice(),
        subscription in option::of(any_subscription_number()),
    ) {
        let choice = AgentChoice { subscription, ..choice };
        let reported = RunnerAgent {
            agent: choice.agent,
            subscription,
            place: AgentPlace::LocalProcess,
            state: AgentLoginState::LoggedIn,
        };

        let written_choice: Value =
            serde_json::to_value(&choice).unwrap_or_default();
        let written_agent: Value =
            serde_json::to_value(reported).unwrap_or_default();

        for written in [&written_choice, &written_agent] {
            let field = written.get(SUBSCRIPTION_FIELD);
            prop_assert_eq!(field.is_some(), subscription.is_some());
        }
        let read_choice: Option<AgentChoice> =
            serde_json::from_value(written_choice).ok();
        let read_agent: Option<RunnerAgent> =
            serde_json::from_value(written_agent).ok();
        prop_assert_eq!(read_choice, Some(choice));
        prop_assert_eq!(read_agent, Some(reported));
    }

    #[test]
    fn test_choose_turn_choice_property_never_changes_the_subscription(
        step_choice in offered_choice(),
        own in option::of(any_subscription_number()),
        other in option::of(any_subscription_number()),
    ) {
        let step_choice = AgentChoice { subscription: own, ..step_choice };
        let wanted = AgentChoice {
            subscription: other,
            ..AgentChoice::plain(step_choice.agent)
        };
        let chat = [message_choosing(ChatAuthor::You, Some(wanted.clone()))];

        let turn_choice = choose_turn_choice(&step_choice, &chat);

        let is_same = step_choice.has_same_subscription(&wanted);
        prop_assert_eq!(is_same, own == other);
        prop_assert_eq!(
            turn_choice.extra_subscription(),
            step_choice.extra_subscription()
        );
        let expected = if is_same { wanted } else { step_choice };
        prop_assert_eq!(turn_choice, expected);
    }
}
