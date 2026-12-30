use proptest::prelude::*;
use serde_json::Value;

use crate::pair_device::device::approver_pairing_properties::desk_cases::{
    check_joined_pairings, check_on_desk,
};
use crate::support::approver_pairing_properties::approver_desk::{
    DESK_CASES, read_approver_words, read_joiner_words, read_request,
    refusing_endings,
};
use crate::support::approver_pairing_properties::at_once::{
    run_at_once, run_both_at_once,
};
use crate::support::approver_pairing_properties::meddling_server::EndingAnswer;
use crate::support::property_failure::fail;

const FEWEST_THREADS: usize = 2;
const MOST_THREADS: usize = 4;

#[test]
fn test_lock_pairings_property_reads_at_once_show_one_transcript() {
    let thread_counts = FEWEST_THREADS..=MOST_THREADS;

    check_joined_pairings(
        DESK_CASES,
        &thread_counts,
        |desk, joined, thread_count| {
            let reading = || read_request(&desk.approver, &joined.code);
            let requests = run_at_once(thread_count, &reading);
            let joiner_words =
                read_joiner_words(&joined.joiner).map_err(fail)?;

            for request in requests {
                let request = request.map_err(fail)?;
                let words = &request["joining"]["fingerprint_words"];
                prop_assert_eq!(words, &joiner_words);
            }
            Ok(())
        },
    );
}

#[test]
fn test_lock_pairings_property_ending_an_old_code_while_reading_the_new() {
    check_on_desk(DESK_CASES, &refusing_endings(), |desk, ending| {
        let ended_pairing = desk.start_and_join().map_err(fail)?;
        read_request(&desk.approver, &ended_pairing.code).map_err(fail)?;
        let read_pairing = desk.start_and_join().map_err(fail)?;
        desk.server.answer_endings(EndingAnswer::Swallowed);

        let ending_task =
            || desk.end(&desk.approver, ending, &ended_pairing.code);
        let reading_task =
            || read_approver_words(&desk.approver, &read_pairing.code);
        let (ended, read_words) =
            run_both_at_once(&ending_task, &reading_task);
        desk.reset_meddling();
        let joiner_words =
            read_joiner_words(&read_pairing.joiner).map_err(fail)?;

        prop_assert_eq!(ended, Ok(Value::Null));
        prop_assert_eq!(read_words, Ok(joiner_words));
        Ok(())
    });
}
