use proptest::prelude::*;

use crate::rendezvous_pairing_properties::approver_desk::{
    DESK_CASES, PairingEnding,
};
use crate::rendezvous_pairing_properties::desk_cases::{
    check_joined_pairings, check_on_desk,
};
use crate::rendezvous_pairing_properties::refused_ending_checks::{
    check_refused_ending_can_be_retried,
    check_refused_ending_forgets_the_code,
    check_refused_ending_keeps_the_other,
};

const MOST_READS: usize = 2;

#[test]
fn test_handle_pairing_command_property_a_refused_cancel_forgets_the_code() {
    check_joined_pairings(
        DESK_CASES,
        &(0..=MOST_READS),
        |desk, joined, reads_before| {
            check_refused_ending_forgets_the_code(
                desk,
                joined,
                PairingEnding::Cancel,
                reads_before,
            )
        },
    );
}

#[test]
fn test_handle_pairing_command_property_a_refused_cancel_keeps_other_codes() {
    check_on_desk(DESK_CASES, &any::<bool>(), |desk, cancels_the_older| {
        let refused_position = usize::from(!cancels_the_older);
        check_refused_ending_keeps_the_other(
            desk,
            PairingEnding::Cancel,
            refused_position,
        )?;
        Ok(())
    });
}

#[test]
fn test_handle_pairing_command_property_a_refused_cancel_can_be_retried() {
    let refusal_counts = 1..=MOST_READS;

    check_joined_pairings(
        DESK_CASES,
        &refusal_counts,
        |desk, joined, refusal_count| {
            check_refused_ending_can_be_retried(
                desk,
                joined,
                PairingEnding::Cancel,
                refusal_count,
            )
        },
    );
}
