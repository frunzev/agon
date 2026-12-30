use std::thread;
use std::time::Duration;

use agon_modules::tasks::ChatAuthor;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::Index;
use serde_json::json;

use crate::device::runner_launch_properties::server_desk::chat_event;
use crate::support::command_builders::prepare_workspace;
use crate::support::property_failure::fail;
use crate::support::run_chat_texts::read_run_chat_texts;
use crate::support::runner_access::{
    claim_started_task, post_events, started_task_command,
};

const OUTAGE_CASES: u32 = 2;
const MOST_LINES: usize = 5;
const OUTAGE_TIME: Duration = Duration::from_millis(700);

proptest! {
    #![proptest_config(ProptestConfig::with_cases(OUTAGE_CASES))]

    #[test]
    fn test_post_run_events_property_an_outage_loses_and_repeats_no_text(
        texts in vec("[a-z]{1,12}", 1..MOST_LINES),
        cut_off in any::<Index>(),
    ) {
        let prepared = prepare_workspace().map_err(fail)?;
        let command = started_task_command(&prepared, "work on");
        let claimed = claim_started_task(prepared, &command).map_err(fail)?;
        let server = &claimed.prepared.server;
        let cut_off_position = cut_off.index(texts.len());

        for (position, text) in texts.iter().enumerate() {
            let events = vec![chat_event(ChatAuthor::Agent, text)];
            if position != cut_off_position {
                post_events(&claimed, events).map_err(fail)?;
                continue;
            }
            server.stop().map_err(fail)?;
            let (posted, returned) = thread::scope(|scope| {
                let returning = scope.spawn(|| {
                    thread::sleep(OUTAGE_TIME);
                    server.start_again()
                });
                (post_events(&claimed, events), returning.join())
            });
            prop_assert!(matches!(returned, Ok(Ok(()))), "{:?}", returned);
            prop_assert_eq!(posted, Ok(()));
        }

        let shown = claimed.prepared.device.run(&json!({
            "command": "show_run",
            "run_id": claimed.assignment.run.id,
        }));
        let shown = shown.map_err(fail)?;
        prop_assert_eq!(read_run_chat_texts(&shown["run"]), texts);
    }
}
