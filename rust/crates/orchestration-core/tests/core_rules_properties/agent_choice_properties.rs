use chrono::DateTime;
use orchestration_core::agent_choice::{AgentChoice, AgentEffort};
use orchestration_core::run::{ChatAuthor, ChatMessage};
use orchestration_core::task::TaskDoer;
use proptest::prelude::*;
use proptest::sample::select;
use serde_json::json;

use crate::core_rules_properties::agent_choice_strategies::{
    EVERY_EFFORT, offered_choice,
};
use crate::entity_strategies::agent_kind;

proptest! {
    #[test]
    fn test_agent_choice_serialize_property_survives_a_round_trip(
        choice in offered_choice(),
    ) {
        let doer = TaskDoer::OneAgent(choice);

        let text = serde_json::to_string(&doer)?;
        let read: TaskDoer = serde_json::from_str(&text)?;

        prop_assert_eq!(read, doer);
    }

    #[test]
    fn test_plain_property_writes_and_reads_the_old_task_doer(
        agent in agent_kind(),
    ) {
        let old_record = json!({ "kind": "one_agent", "agent": agent });

        let read: TaskDoer = serde_json::from_value(old_record.clone())?;
        let written = serde_json::to_value(&read)?;

        prop_assert_eq!(read, TaskDoer::OneAgent(AgentChoice::plain(agent)));
        prop_assert_eq!(written, old_record);
    }

    #[test]
    fn test_name_for_programs_property_is_the_name_on_the_wire(
        effort in select(&EVERY_EFFORT[..]),
    ) {
        let name = effort.name_for_programs();

        prop_assert_eq!(serde_json::to_value(effort)?, json!(name));
        let read: AgentEffort = serde_json::from_value(json!(name))?;
        prop_assert_eq!(read, effort);
    }

    #[test]
    fn test_chat_message_serialize_property_leaves_out_an_absent_choice(
        text in any::<String>(),
        choice in proptest::option::of(offered_choice()),
    ) {
        let message = ChatMessage {
            at: DateTime::UNIX_EPOCH,
            author: ChatAuthor::You,
            text,
            is_error: false,
            waiting_to_send: false,
            choice,
        read_at: None,
};

        let written = serde_json::to_value(&message)?;

        let is_written = written.get("choice").is_some();
        prop_assert_eq!(is_written, message.choice.is_some());
        let read: ChatMessage = serde_json::from_value(written)?;
        prop_assert_eq!(read, message);
    }
}
