use proptest::prelude::*;
use serde_json::json;

use crate::run_task::device::node_runtime_properties::watch_properties::active_status_strategy;
use crate::support::command_handler_properties::handler_desk::count_requests_to;
use crate::support::node_runtime_properties::watch_desk::{
    OwnRunDesk, REST_END_LIMIT, claim_own_run, open_own_run_desk, watch_run,
};
use crate::support::property_failure::fail;
use crate::support::waiting::wait_for;

const REST_CASES: u32 = 2;
const FEWEST_FURTHER_LOOKS: usize = 5;
const MOST_FURTHER_LOOKS: usize = 10;
const GET_METHOD: &str = "GET";
const RUNS_PATH: &str = "/runs/";

fn look_repeatedly(
    desk: &OwnRunDesk,
    look_count: usize,
) -> Result<(), String> {
    for _ in 0..look_count {
        watch_run(&desk.prepared.device, &desk.run_id)?;
    }
    Ok(())
}

fn count_changes(desk: &OwnRunDesk) -> Result<usize, String> {
    let poll = json!({ "command": "poll_events", "after": 0 });
    let events = desk.prepared.device.run(&poll)?;
    let notifications = events["notifications"].as_array();
    notifications
        .map(Vec::len)
        .ok_or_else(|| "the app server listed no changes".to_owned())
}

fn count_run_questions(desk: &OwnRunDesk) -> usize {
    let run_path = format!("{RUNS_PATH}{}", desk.run_id);
    count_requests_to(&desk.prepared.server, GET_METHOD, &run_path)
}

fn check_looks_ask_once_per_change(
    desk: &OwnRunDesk,
    further_looks: usize,
) -> Result<(), TestCaseError> {
    let earlier_questions = count_run_questions(desk);
    let look_count = count_changes(desk).map_err(fail)? + further_looks;

    look_repeatedly(desk, look_count).map_err(fail)?;

    let questions = count_run_questions(desk) - earlier_questions;
    let changes = count_changes(desk).map_err(fail)?;
    prop_assert!(questions <= 1 + changes, "{} > 1 + {}", questions, changes);
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REST_CASES))]

    #[test]
    fn test_rest_property_a_run_is_asked_for_once_per_change(
        further_looks in FEWEST_FURTHER_LOOKS..=MOST_FURTHER_LOOKS,
        status in active_status_strategy(),
    ) {
        let desk = open_own_run_desk().map_err(fail)?;

        check_looks_ask_once_per_change(&desk, further_looks)?;
        claim_own_run(&desk, status).map_err(fail)?;
        check_looks_ask_once_per_change(&desk, further_looks)?;
    }

    #[test]
    fn test_note_change_property_a_lost_server_ends_the_rest(
        look_count in 1..=MOST_FURTHER_LOOKS,
    ) {
        let desk = open_own_run_desk().map_err(fail)?;
        look_repeatedly(&desk, look_count).map_err(fail)?;

        desk.prepared.server.stop().map_err(fail)?;
        let problem = wait_for(REST_END_LIMIT, "the lost server", || {
            let look = watch_run(&desk.prepared.device, &desk.run_id);
            Ok(look.err())
        });

        prop_assert!(problem.is_ok(), "{:?}", problem);
    }
}
