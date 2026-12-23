use std::sync::Mutex;

use proptest::prelude::*;
use serde_json::{Value, json};

use crate::rendezvous_pairing_properties::approver_desk::{
    DESK_CASES, JoinedPairing, NOT_STARTED_HERE, PairingEnding,
    pairing_endings, read_join_state, read_request, read_status_problem,
    start_pairing,
};
use crate::rendezvous_pairing_properties::at_once::run_at_once;
use crate::rendezvous_pairing_properties::command_device::crossing_relay_choices;
use crate::rendezvous_pairing_properties::desk_cases::{
    check_on_desk, open_joined_bare_desk, read_request_after_restart,
};
use crate::rendezvous_pairing_properties::pairing_actions::NO_PEER_ENDPOINT;
use crate::support::test_device::fail;

const NOBODY_JOINED: &str = "nobody has entered the pairing code yet";
const FEWEST_CODES: usize = 2;
const MOST_CODES: usize = 3;
const MOST_READS_BEFORE_RESTART: usize = 2;

#[test]
fn test_withdraw_when_published_property_an_early_ending_leaves_no_problem() {
    check_on_desk(DESK_CASES, &pairing_endings(), |desk, ending| {
        let session = start_pairing(&desk.approver).map_err(fail)?;
        let code = session["code"].clone();

        let ended = desk.end(&desk.approver, ending, &code);
        let status_problem =
            read_status_problem(&desk.approver).map_err(fail)?;
        let read_after_ending = read_request(&desk.approver, &code);

        prop_assert_eq!(status_problem, Value::Null);
        match ending {
            PairingEnding::Approve => {
                prop_assert_eq!(ended, Err(NOBODY_JOINED.to_owned()));
                let still_waiting = read_after_ending.map_err(fail)?;
                prop_assert_eq!(&still_waiting["joining"], &Value::Null);
            }
            PairingEnding::Cancel | PairingEnding::Reject => {
                prop_assert_eq!(ended, Ok(Value::Null));
                prop_assert!(read_after_ending.is_err());
            }
        }
        Ok(())
    });
}

#[test]
fn test_withdraw_when_published_property_codes_ended_at_once_all_end() {
    let endings_at_once = (pairing_endings(), FEWEST_CODES..=MOST_CODES);

    check_on_desk(
        DESK_CASES,
        &endings_at_once,
        |desk, (ending, code_count)| {
            let mut joined_pairings: Vec<JoinedPairing> = Vec::new();
            let mut codes = Vec::new();
            for _ in 0..code_count {
                let joined = desk.start_and_join().map_err(fail)?;
                read_request(&desk.approver, &joined.session["code"])
                    .map_err(fail)?;
                codes.push(joined.session["code"].clone());
                joined_pairings.push(joined);
            }

            let codes_left = Mutex::new(codes);
            let ending_task = || desk.end_next(&codes_left, ending);
            let endings = run_at_once(code_count, &ending_task);
            let status_problem =
                read_status_problem(&desk.approver).map_err(fail)?;

            for ended in endings {
                prop_assert_eq!(ended, Ok(Value::Null));
            }
            for joined in &joined_pairings {
                let join_state =
                    read_join_state(&joined.joiner).map_err(fail)?;
                prop_assert_eq!(join_state, ending.expected_join_state());
            }
            prop_assert_eq!(status_problem, Value::Null);
            Ok(())
        },
    );
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(DESK_CASES))]

    #[test]
    fn test_withdraw_when_published_property_a_failing_read_withdraws_quietly(
        reads_before_restart in 0..=MOST_READS_BEFORE_RESTART,
    ) {
        let (desk, read_after_restart) =
            read_request_after_restart(reads_before_restart)?;
        let status_problem =
            read_status_problem(&desk.approver).map_err(fail)?;

        prop_assert_eq!(read_after_restart, Err(NOT_STARTED_HERE.to_owned()));
        prop_assert_eq!(status_problem, Value::Null);
    }

    #[test]
    fn test_withdraw_announced_code_property_no_board_is_needed_to_end(
        peer_relay in crossing_relay_choices(),
        ending in pairing_endings(),
    ) {
        let (desk, joined) = open_joined_bare_desk(peer_relay)?;
        read_request(&desk.approver, &joined.code).map_err(fail)?;

        let observed =
            desk.end_and_observe(ending, &joined).map_err(fail)?;

        let reply_problem = &joined.session["rendezvous_problem"];
        prop_assert_eq!(reply_problem, &json!(NO_PEER_ENDPOINT));
        prop_assert_eq!(observed.ended, Ok(Value::Null));
        prop_assert_eq!(observed.status_problem, Value::Null);
        prop_assert_eq!(observed.join_state, ending.expected_join_state());
    }
}
