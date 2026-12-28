use std::time::Instant;

use orchestration_api::work::RunEvent;
use orchestration_core::identifiers::generate_uuid;
use orchestration_core::run::StepStatus;
use orchestration_node::live_link_messages::RunnerMessage;
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::node_runtime_properties::refusal_desk::{
    REFUSAL_REASON_PATTERN, REFUSAL_START, open_refusing_desk,
};
use crate::node_runtime_properties::watch_desk::{
    NO_ACTIVE_RUNNER, UNREACHABLE_LINK, read_watch_problem, watch_claimed_run,
    watch_run,
};
use crate::runner_bridge_properties::scripted_desk::{
    LINK_LIMIT, QUIET_PAUSE, ScriptedDesk, is_linked_view, open_scripted_desk,
    read_events, session_events,
};
use crate::runner_bridge_properties::scripted_runner::Opening;
use crate::support::runner_access::claim_next_assignment;
use crate::support::test_device::fail;
use crate::support::waiting::wait_for;

const WATCH_CASES: u32 = 1;
const MOST_EVENTS: usize = 6;
const MOST_LOOKS: usize = 3;
const FOLLOW_UP: &str = "Please go on";
const LOST_AT_FIELD: &str = "link_lost_at";

fn send_events_then_drop_link(
    desk: &ScriptedDesk,
    events: &[RunEvent],
) -> Result<(), String> {
    let message = RunnerMessage::Events {
        events: events.to_vec(),
    };
    desk.runner.send_to_every_link(&message);
    std::thread::sleep(QUIET_PAUSE);
    desk.runner.close_every_link();
    desk.wait_until_lost()?;
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(WATCH_CASES))]

    #[test]
    fn test_start_property_events_right_after_accepting_arrive(
        event_count in 1..MOST_EVENTS,
    ) {
        let events = session_events("early", event_count);
        let opening = Opening::AcceptThenSend(vec![RunnerMessage::Events {
            events: events.clone(),
        }]);
        let desk = open_scripted_desk(opening).map_err(fail)?;

        let collected = desk.collect_events(event_count).map_err(fail)?;

        prop_assert_eq!(collected, events);
    }

    #[test]
    fn test_start_property_a_link_closed_at_once_is_noticed(
        _seed in any::<u8>(),
    ) {
        let desk = open_scripted_desk(Opening::AcceptThenClose)
            .map_err(fail)?;

        let deadline = Instant::now() + LINK_LIMIT;
        while desk.runner.count_watches() < 2 && Instant::now() < deadline {
            desk.watch().map_err(fail)?;
            std::thread::sleep(QUIET_PAUSE);
        }

        prop_assert!(desk.runner.count_watches() >= 2);
    }

    #[test]
    fn test_start_property_undelivered_events_survive_a_new_link(
        event_count in 1..MOST_EVENTS,
    ) {
        let desk = open_scripted_desk(Opening::Accept).map_err(fail)?;
        desk.watch().map_err(fail)?;
        let events = session_events("kept", event_count);
        send_events_then_drop_link(&desk, &events).map_err(fail)?;

        let collected = desk.collect_events(event_count).map_err(fail)?;

        prop_assert_eq!(collected, events);
        prop_assert_eq!(desk.runner.count_watches(), 2);
    }

    #[test]
    fn test_stop_property_stopping_twice_is_harmless(
        stop_count in 2_usize..4,
    ) {
        let desk = open_scripted_desk(Opening::Accept).map_err(fail)?;
        desk.watch().map_err(fail)?;

        let mut replies = Vec::new();
        for _ in 0..stop_count {
            replies.push(desk.stop_watching());
        }
        let view = desk.watch().map_err(fail)?;

        for reply in replies {
            prop_assert_eq!(reply, Ok(Value::Null));
        }
        prop_assert!(is_linked_view(&view), "{}", view);
    }

    #[test]
    fn test_stop_property_an_unwatched_run_stops_quietly(
        _seed in any::<u8>(),
    ) {
        let desk = open_scripted_desk(Opening::Accept).map_err(fail)?;
        let unknown_run = generate_uuid().to_string();

        let stopped = desk.stop_watching();
        let stopped_unknown = desk.claimed.prepared.device.run(&json!({
            "command": "stop_watching_run",
            "run_id": unknown_run,
        }));

        prop_assert_eq!(stopped, Ok(Value::Null));
        prop_assert_eq!(stopped_unknown, Ok(Value::Null));
        prop_assert_eq!(desk.runner.count_watches(), 0);
    }

    #[test]
    fn test_rest_property_a_run_that_goes_on_is_linked_again(
        look_count in 1..=MOST_LOOKS,
    ) {
        let desk = open_scripted_desk(Opening::Accept).map_err(fail)?;
        desk.change_step(StepStatus::Done).map_err(fail)?;
        for _ in 0..look_count {
            let view = desk.watch().map_err(fail)?;
            prop_assert_eq!(read_watch_problem(&view), NO_ACTIVE_RUNNER);
        }

        desk.send_chat(FOLLOW_UP).map_err(fail)?;
        let claimed = &desk.claimed;
        claim_next_assignment(&claimed.runner, &claimed.runtime)
            .map_err(fail)?;
        desk.change_step(StepStatus::Running).map_err(fail)?;
        let linked = wait_for(LINK_LIMIT, "the watch to be linked", || {
            let view = desk.watch()?;
            Ok(is_linked_view(&view).then_some(()))
        });

        prop_assert!(linked.is_ok(), "{:?}", linked);
    }

    #[test]
    fn test_record_unreachable_property_a_refusal_names_the_reason(
        reason in REFUSAL_REASON_PATTERN,
    ) {
        let desk = open_refusing_desk(&reason).map_err(fail)?;

        let view = watch_claimed_run(&desk).map_err(fail)?;
        let again = watch_claimed_run(&desk).map_err(fail)?;

        let expected = format!("{REFUSAL_START}{reason}");
        prop_assert_eq!(read_watch_problem(&view), expected.clone());
        prop_assert_eq!(read_watch_problem(&again), expected);
        prop_assert_eq!(&view["link"], &json!(UNREACHABLE_LINK));
        prop_assert_eq!(&view[LOST_AT_FIELD], &Value::Null);
    }

    #[test]
    fn test_record_unreachable_property_keeps_the_first_lost_time(
        _seed in any::<u8>(),
    ) {
        let desk = open_scripted_desk(Opening::Accept).map_err(fail)?;
        desk.watch().map_err(fail)?;
        desk.runner.close_every_link();
        let lost = desk.wait_until_lost().map_err(fail)?;
        desk.change_step(StepStatus::Done).map_err(fail)?;

        let view = desk.watch().map_err(fail)?;
        let shown = desk.show_run().map_err(fail)?;

        prop_assert_eq!(read_watch_problem(&view), NO_ACTIVE_RUNNER);
        prop_assert_eq!(&shown[LOST_AT_FIELD], &lost[LOST_AT_FIELD]);
        prop_assert_eq!(&view[LOST_AT_FIELD], &lost[LOST_AT_FIELD]);
    }

    #[test]
    fn test_keep_devices_known_property_a_revoked_runner_loses_the_watch(
        _seed in any::<u8>(),
    ) {
        let desk = open_scripted_desk(Opening::Accept).map_err(fail)?;
        let linked = desk.watch().map_err(fail)?;

        desk.revoke_runner().map_err(fail)?;
        let lost = desk.wait_until_lost();
        let watched_again = desk.watch().map_err(fail)?;

        prop_assert!(is_linked_view(&linked), "{}", linked);
        prop_assert!(lost.is_ok(), "{:?}", lost);
        prop_assert!(!is_linked_view(&watched_again), "{}", watched_again);
        prop_assert_eq!(desk.runner.count_watches(), 1);
    }

    #[test]
    fn test_record_unreachable_property_keeps_undelivered_events(
        event_count in 1..MOST_EVENTS,
    ) {
        let desk = open_scripted_desk(Opening::Accept).map_err(fail)?;
        desk.watch().map_err(fail)?;
        let events = session_events("unread", event_count);
        send_events_then_drop_link(&desk, &events).map_err(fail)?;
        desk.change_step(StepStatus::Done).map_err(fail)?;

        let view = watch_run(&desk.claimed.prepared.device, &desk.run_id())
            .map_err(fail)?;

        prop_assert_eq!(read_watch_problem(&view), NO_ACTIVE_RUNNER);
        prop_assert_eq!(read_events(&view).map_err(fail)?, events);
    }
}
