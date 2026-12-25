use orchestration_core::agent_choice::AgentChoice;
use orchestration_core::run::{ChatAuthor, ChatMessage};
use orchestration_core::turn_choice::choose_turn_choice;
use proptest::collection::vec;
use proptest::option;
use proptest::prelude::*;
use proptest::sample::select;

use crate::core_rules_properties::agent_choice_strategies::{
    EVERY_EFFORT, message_choosing, offered_choice,
};

fn any_chat() -> impl Strategy<Value = Vec<ChatMessage>> {
    let author =
        select(vec![ChatAuthor::You, ChatAuthor::Agent, ChatAuthor::Tool]);
    let message = (author, option::of(offered_choice()))
        .prop_map(|(author, choice)| message_choosing(author, choice));
    vec(message, 0..6)
}

proptest! {
    #[test]
    fn test_choose_turn_choice_property_a_silent_chat_keeps_the_choice(
        step_choice in offered_choice(),
        message_count in 0_usize..5,
    ) {
        let chat =
            vec![message_choosing(ChatAuthor::You, None); message_count];

        prop_assert_eq!(choose_turn_choice(&step_choice, &chat), step_choice);
    }

    #[test]
    fn test_choose_turn_choice_property_only_the_person_decides(
        step_choice in offered_choice(),
        efforts in vec(option::of(select(&EVERY_EFFORT[..])), 1..5),
        author in select(vec![ChatAuthor::Agent, ChatAuthor::Tool]),
    ) {
        let mut chat = Vec::new();
        for effort in efforts {
            let choice = AgentChoice {
                effort,
                ..step_choice.clone()
            };
            chat.push(message_choosing(author, Some(choice)));
        }

        prop_assert_eq!(choose_turn_choice(&step_choice, &chat), step_choice);
    }

    #[test]
    fn test_choose_turn_choice_property_the_latest_message_decides(
        step_choice in offered_choice(),
        chat in any_chat(),
        effort in option::of(select(&EVERY_EFFORT[..])),
    ) {
        let latest = AgentChoice {
            effort,
            ..AgentChoice::plain(step_choice.agent)
        };
        let mut chat = chat;
        chat.push(message_choosing(ChatAuthor::You, Some(latest.clone())));
        chat.push(message_choosing(ChatAuthor::You, None));

        prop_assert_eq!(choose_turn_choice(&step_choice, &chat), latest);
    }

    #[test]
    fn test_choose_turn_choice_property_never_changes_the_agent(
        step_choice in offered_choice(),
        chat in any_chat(),
    ) {
        let turn_choice = choose_turn_choice(&step_choice, &chat);

        prop_assert_eq!(turn_choice.agent, step_choice.agent);
        let mut stated_choices = vec![step_choice];
        for message in chat {
            if message.author == ChatAuthor::You {
                stated_choices.extend(message.choice);
            }
        }
        prop_assert!(stated_choices.contains(&turn_choice));
    }
}
