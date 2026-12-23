use proptest::prelude::*;
use serde_json::{Value, json};

use crate::rendezvous_pairing_properties::approver_desk::{
    ApproverDesk, DESK_CASES, PairingEnding, read_status_problem,
    start_pairing,
};
use crate::rendezvous_pairing_properties::command_device::crossing_relay_choices;
use crate::rendezvous_pairing_properties::desk_cases::{
    check_joined_pairings, check_on_desk,
};
use crate::rendezvous_pairing_properties::meddling_server::EndingAnswer;
use crate::rendezvous_pairing_properties::refused_ending_checks::{
    check_refused_ending_can_be_retried,
    check_refused_ending_forgets_the_code,
    check_refused_ending_keeps_the_other,
};
use crate::support::test_device::fail;

const MOST_READS: usize = 2;
const NO_PEER_ENDPOINT: &str = "this node has no peer endpoint";

fn refusable_endings() -> impl Strategy<Value = PairingEnding> {
    prop_oneof![Just(PairingEnding::Reject), Just(PairingEnding::Cancel)]
}

#[test]
fn test_end_pairing_property_a_refused_ending_forgets_the_code() {
    let refusals = (refusable_endings(), 0..=MOST_READS);

    check_joined_pairings(
        DESK_CASES,
        &refusals,
        |desk, joined, (ending, reads_before)| {
            check_refused_ending_forgets_the_code(
                desk,
                joined,
                ending,
                reads_before,
            )
        },
    );
}

#[test]
fn test_end_pairing_property_a_refused_reject_keeps_other_codes() {
    check_on_desk(DESK_CASES, &any::<bool>(), |desk, rejects_the_older| {
        let refused_position = usize::from(!rejects_the_older);
        let kept = check_refused_ending_keeps_the_other(
            desk,
            PairingEnding::Reject,
            refused_position,
        )?;
        let approved_kept = desk.approve(&desk.approver, &kept.code);

        prop_assert_eq!(approved_kept, Ok(Value::Null));
        Ok(())
    });
}

#[test]
fn test_end_pairing_property_a_refused_reject_can_be_retried() {
    let refusal_counts = 1..=MOST_READS;

    check_joined_pairings(
        DESK_CASES,
        &refusal_counts,
        |desk, joined, refusal_count| {
            check_refused_ending_can_be_retried(
                desk,
                joined,
                PairingEnding::Reject,
                refusal_count,
            )
        },
    );
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(DESK_CASES))]

    #[test]
    fn test_end_pairing_property_a_refused_reject_clears_the_problem(
        peer_relay in crossing_relay_choices(),
        ending in refusable_endings(),
    ) {
        let desk = ApproverDesk::open_bare(peer_relay).map_err(fail)?;
        let session = start_pairing(&desk.approver).map_err(fail)?;
        let problem_before =
            read_status_problem(&desk.approver).map_err(fail)?;

        desk.server.answer_endings(EndingAnswer::Refused);
        let refused = desk.end(&desk.approver, ending, &session["code"]);
        desk.reset_meddling();
        let problem_after =
            read_status_problem(&desk.approver).map_err(fail)?;

        prop_assert_eq!(problem_before, json!(NO_PEER_ENDPOINT));
        prop_assert!(refused.is_err(), "{:?}", refused);
        prop_assert_eq!(problem_after, Value::Null);
    }
}
