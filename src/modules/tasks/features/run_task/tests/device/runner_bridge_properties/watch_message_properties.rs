use std::thread;

use agon_modules::projects::RepositoryBranches;
use agon_modules::tasks::{FileAnswer, RunnerMessage};
use proptest::prelude::*;

use crate::run_task::device::runner_bridge_properties::scripted_desk::{
    QUIET_PAUSE, is_linked_view, open_scripted_desk, session_events,
    watch_in_parallel,
};
use crate::run_task::device::runner_bridge_properties::scripted_runner::Opening;
use crate::support::property_failure::fail;
use crate::support::run_chat_texts::read_run_chat_texts;

const WATCH_CASES: u32 = 1;
const MOST_EVENTS: usize = 6;
const MOST_MESSAGES: usize = 4;
const CHAT_PATTERN: &str =
    "[A-Za-z\u{e9}\u{4e16}][A-Za-z0-9 \u{e9}\u{4e16}]{0,24}";
const UNREADABLE_FRAME: &[u8] = b"{ not a runner message";

fn files_answer() -> RunnerMessage {
    RunnerMessage::Answered {
        answer: FileAnswer::Branches {
            branches: RepositoryBranches::default(),
        },
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(WATCH_CASES))]

    #[test]
    fn test_handle_run_command_property_a_watched_run_chats_by_the_server(
        texts in prop::collection::vec(CHAT_PATTERN, 1..MOST_MESSAGES),
    ) {
        let desk = open_scripted_desk(Opening::Accept).map_err(fail)?;
        desk.watch().map_err(fail)?;

        for text in &texts {
            desk.send_chat(text).map_err(fail)?;
        }
        let shown = desk.show_run().map_err(fail)?;
        thread::sleep(QUIET_PAUSE);

        prop_assert_eq!(read_run_chat_texts(&shown["run"]), texts);
        prop_assert_eq!(desk.runner.received().len(), 1);
    }

    #[test]
    fn test_read_host_messages_property_a_refusal_ends_the_link(
        reason in "[a-zA-Z0-9 .,]{1,40}",
    ) {
        let desk = open_scripted_desk(Opening::Accept).map_err(fail)?;
        desk.watch().map_err(fail)?;

        desk.runner.send_to_every_link(&RunnerMessage::Refused { reason });
        desk.wait_until_lost().map_err(fail)?;
        let view = desk.watch().map_err(fail)?;

        prop_assert!(is_linked_view(&view), "{}", view);
        prop_assert_eq!(desk.runner.count_watches(), 2);
    }

    #[test]
    fn test_read_host_messages_property_files_during_a_watch_end_it(
        _seed in any::<u8>(),
    ) {
        let desk = open_scripted_desk(Opening::Accept).map_err(fail)?;
        desk.watch().map_err(fail)?;

        desk.runner.send_to_every_link(&files_answer());
        let lost = desk.wait_until_lost();

        prop_assert!(lost.is_ok(), "{:?}", lost);
    }

    #[test]
    fn test_read_host_messages_property_an_unreadable_frame_ends_it(
        extra_bytes in prop::collection::vec(any::<u8>(), 0..8),
    ) {
        let desk = open_scripted_desk(Opening::Accept).map_err(fail)?;
        desk.watch().map_err(fail)?;
        let frame = [UNREADABLE_FRAME, &extra_bytes].concat();

        desk.runner.send_frame_to_every_link(&frame);
        let lost = desk.wait_until_lost();

        prop_assert!(lost.is_ok(), "{:?}", lost);
    }

    #[test]
    fn test_lock_table_property_parallel_watches_deliver_events_once(
        event_count in 1..MOST_EVENTS,
    ) {
        let desk = open_scripted_desk(Opening::Accept).map_err(fail)?;
        for reply in watch_in_parallel(&desk) {
            reply.map_err(fail)?;
        }
        let events = session_events("parallel", event_count);

        let message = RunnerMessage::Events {
            events: events.clone(),
        };
        desk.runner.send_to_every_link(&message);
        let collected = desk.collect_events(event_count).map_err(fail)?;

        prop_assert_eq!(collected, events);
    }

    #[test]
    fn test_lock_table_property_parallel_stops_and_watches_stay_defined(
        round_count in 1_usize..3,
    ) {
        let desk = open_scripted_desk(Opening::Accept).map_err(fail)?;

        let replies = thread::scope(|scope| {
            let mut running = Vec::new();
            for _ in 0..round_count {
                running.push(scope.spawn(|| desk.watch()));
                running.push(scope.spawn(|| desk.stop_watching()));
            }
            let mut replies = Vec::new();
            for handle in running {
                let reply = handle.join();
                replies.push(reply.unwrap_or_else(|_| Err("panicked".into())));
            }
            replies
        });
        let view = desk.watch().map_err(fail)?;

        for reply in replies {
            prop_assert!(reply.is_ok(), "{:?}", reply);
        }
        prop_assert!(is_linked_view(&view), "{}", view);
    }
}
