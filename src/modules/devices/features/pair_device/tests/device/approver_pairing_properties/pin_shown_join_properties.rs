use proptest::prelude::*;

use crate::pair_device::device::approver_pairing_properties::desk_cases::{
    check_changed_join_is_refused, check_joined_pairings, check_on_desk,
};
use crate::support::approver_pairing_properties::approver_desk::{
    DESK_CASES, TRANSCRIPT_CHANGED, changing_rewrites, joiner_side_rewrites,
    read_approver_words, read_joiner_words, read_request,
};
use crate::support::property_failure::fail;

const FEWEST_READS: usize = 2;
const MOST_READS: usize = 5;
const MOST_MEDDLED_READS: usize = 3;

#[test]
fn test_pin_shown_join_property_repeated_reads_show_the_same_words() {
    check_on_desk(
        DESK_CASES,
        &(FEWEST_READS..=MOST_READS),
        |desk, read_count| {
            let earlier_reveals = desk.server.list_revealed_nonces().len();
            let joined = desk.start_and_join().map_err(fail)?;
            let code = joined.session["code"].clone();

            let mut shown_words = Vec::new();
            for _ in 0..read_count {
                let words = read_approver_words(&desk.approver, &code)
                    .map_err(fail)?;
                shown_words.push(words);
            }
            let joiner_words =
                read_joiner_words(&joined.joiner).map_err(fail)?;
            let case_reveals =
                desk.server.list_revealed_nonces().len() - earlier_reveals;

            for words in &shown_words {
                prop_assert_eq!(words, &joiner_words);
            }
            prop_assert_eq!(case_reveals, 1);
            Ok(())
        },
    );
}

#[test]
fn test_pin_shown_join_property_a_changed_joining_device_is_refused() {
    check_joined_pairings(
        DESK_CASES,
        &changing_rewrites(),
        |desk, joined, rewrite| {
            check_changed_join_is_refused(desk, joined, rewrite)
        },
    );
}

#[test]
fn test_pin_shown_join_property_the_first_shown_device_stays_pinned() {
    let meddled_reads = (changing_rewrites(), 1..=MOST_MEDDLED_READS);

    check_joined_pairings(
        DESK_CASES,
        &meddled_reads,
        |desk, joined, (rewrite, meddled_count)| {
            let first_words =
                read_approver_words(&desk.approver, &joined.code)
                    .map_err(fail)?;

            desk.server.rewrite_joining(Some(rewrite));
            for _ in 0..meddled_count {
                let meddled_read = read_request(&desk.approver, &joined.code);
                prop_assert_eq!(
                    meddled_read,
                    Err(TRANSCRIPT_CHANGED.to_owned())
                );
            }
            desk.reset_meddling();
            let words_again =
                read_approver_words(&desk.approver, &joined.code)
                    .map_err(fail)?;

            prop_assert_eq!(words_again, first_words);
            Ok(())
        },
    );
}

#[test]
fn test_pin_shown_join_property_a_swapped_first_device_never_matches() {
    check_joined_pairings(
        DESK_CASES,
        &joiner_side_rewrites(),
        |desk, joined, rewrite| {
            desk.server.rewrite_joining(Some(rewrite));
            let swapped_words =
                read_approver_words(&desk.approver, &joined.code)
                    .map_err(fail)?;
            desk.reset_meddling();
            let joiner_words =
                read_joiner_words(&joined.joiner).map_err(fail)?;
            let genuine_read = read_request(&desk.approver, &joined.code);
            let genuine_approval = desk.approve(&desk.approver, &joined.code);

            prop_assert_ne!(swapped_words, joiner_words);
            prop_assert_eq!(genuine_read, Err(TRANSCRIPT_CHANGED.to_owned()));
            prop_assert_eq!(
                genuine_approval,
                Err(TRANSCRIPT_CHANGED.to_owned())
            );
            Ok(())
        },
    );
}
