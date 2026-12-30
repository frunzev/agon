use agon_modules::tasks::RunnerMessage;
use proptest::prelude::*;

use crate::run_task::device::runner_bridge_properties::scripted_desk::{
    is_linked_view, open_scripted_desk, session_events,
};
use crate::run_task::device::runner_bridge_properties::scripted_runner::Opening;
use crate::support::property_failure::fail;

const SURVIVAL_CASES: u32 = 1;
const MOST_ACCEPTANCES: usize = 3;
const MOST_EVENTS: usize = 4;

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
}
