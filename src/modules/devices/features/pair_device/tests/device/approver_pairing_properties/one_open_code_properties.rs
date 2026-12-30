use proptest::prelude::*;
use serde_json::json;

use crate::pair_device::device::approver_pairing_properties::desk_cases::check_on_desk;
use crate::support::approver_pairing_properties::approver_desk::{
    APPROVED_STATE, DESK_CASES, pairing_endings, read_approver_words,
    read_join_state, read_joiner_words, read_request, start_pairing,
};
use crate::support::approver_pairing_properties::at_once::run_at_once;
use crate::support::property_failure::fail;

const MOST_EARLIER_CODES: usize = 3;
const FEWEST_THREADS: usize = 2;
const MOST_THREADS: usize = 4;

#[test]
fn test_start_pairing_property_a_new_code_ends_every_earlier_one() {
    let earlier_counts = 1..=MOST_EARLIER_CODES;

    check_on_desk(DESK_CASES, &earlier_counts, |desk, earlier_count| {
        let mut earlier_codes = Vec::new();
        for _ in 0..earlier_count {
            let session = start_pairing(&desk.approver).map_err(fail)?;
            earlier_codes.push(session["code"].clone());
        }

        let newest = desk.start_and_join().map_err(fail)?;
        for earlier_code in &earlier_codes {
            let read = read_request(&desk.approver, earlier_code);
            prop_assert!(read.is_err(), "{:?}", read);
        }
        let approver_words =
            read_approver_words(&desk.approver, &newest.code).map_err(fail)?;
        let joiner_words = read_joiner_words(&newest.joiner).map_err(fail)?;

        prop_assert_eq!(approver_words, joiner_words);
        Ok(())
    });
}

#[test]
fn test_start_pairing_property_an_earlier_joiner_is_never_approved() {
    check_on_desk(DESK_CASES, &pairing_endings(), |desk, ending| {
        let earlier = desk.start_and_join().map_err(fail)?;
        read_request(&desk.approver, &earlier.code).map_err(fail)?;
        let newest = desk.start_and_join().map_err(fail)?;

        let ended = desk.end(&desk.approver, ending, &earlier.code);
        let earlier_state = read_join_state(&earlier.joiner);
        let observed = desk.end_and_observe(ending, &newest).map_err(fail)?;

        prop_assert!(ended.is_err(), "{:?}", ended);
        prop_assert_ne!(earlier_state, Ok(json!(APPROVED_STATE)));
        prop_assert_eq!(observed.join_state, ending.expected_join_state());
        Ok(())
    });
}

#[test]
fn test_start_pairing_property_codes_started_at_once_leave_one_open() {
    let thread_counts = FEWEST_THREADS..=MOST_THREADS;

    check_on_desk(DESK_CASES, &thread_counts, |desk, thread_count| {
        let starting = || start_pairing(&desk.approver);
        let started = run_at_once(thread_count, &starting);

        let mut open_sessions = Vec::new();
        for session in started.into_iter().flatten() {
            if read_request(&desk.approver, &session["code"]).is_ok() {
                open_sessions.push(session);
            }
        }
        prop_assert_eq!(open_sessions.len(), 1, "{:?}", open_sessions);

        let open_session = &open_sessions[0];
        let joiner = desk.join(open_session).map_err(fail)?;
        let approver_words =
            read_approver_words(&desk.approver, &open_session["code"])
                .map_err(fail)?;
        let joiner_words = read_joiner_words(&joiner).map_err(fail)?;
        prop_assert_eq!(approver_words, joiner_words);
        Ok(())
    });
}
