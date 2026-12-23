use std::thread;

use orchestration_node::live_link_messages::RunnerMessage;
use proptest::prelude::*;
use serde_json::json;

use crate::node_runtime_properties::watch_desk::UNREACHABLE_LINK;
use crate::runner_bridge_properties::scripted_desk::{
    QUIET_PAUSE, is_linked_view, open_scripted_desk, session_events,
};
use crate::runner_bridge_properties::scripted_runner::Opening;
use crate::support::test_device::fail;

const SURVIVAL_CASES: u32 = 1;
const MOST_ACCEPTANCES: usize = 3;
const MOST_EVENTS: usize = 4;
const CHAT_PATTERN: &str = "undelivered [a-z]{8,16}";

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SURVIVAL_CASES))]

    #[test]
    fn test_read_host_messages_property_repeated_acceptance_changes_nothing(
        acceptance_count in 1..=MOST_ACCEPTANCES,
        event_count in 1..=MOST_EVENTS,
    ) {
        let desk = open_scripted_desk(Opening::Accept).map_err(fail)?;
        desk.watch().map_err(fail)?;
        let events = session_events("accepted", event_count);

        for _ in 0..acceptance_count {
            desk.runner.send_to_every_link(&RunnerMessage::Accepted);
        }
        desk.runner.send_to_every_link(&RunnerMessage::Events {
            events: events.clone(),
        });
        let collected = desk.collect_events(event_count).map_err(fail)?;
        let view = desk.watch().map_err(fail)?;

        prop_assert_eq!(collected, events);
        prop_assert!(is_linked_view(&view), "{}", view);
        prop_assert_eq!(desk.runner.count_watches(), 1);
    }

    #[test]
    fn test_send_chat_property_a_deaf_runner_is_reached_by_the_server(
        text in CHAT_PATTERN,
    ) {
        let desk = open_scripted_desk(Opening::AcceptThenStopListening)
            .map_err(fail)?;
        let linked = desk.watch().map_err(fail)?;
        thread::sleep(QUIET_PAUSE);

        let sent = desk.send_chat(&text);
        let shown = desk.show_run().map_err(fail)?;

        prop_assert!(is_linked_view(&linked), "{}", linked);
        prop_assert!(sent.is_ok(), "{:?}", sent);
        prop_assert_eq!(&shown["link"], &json!(UNREACHABLE_LINK));
        prop_assert!(shown.to_string().contains(&text), "{}", shown);
    }
}
