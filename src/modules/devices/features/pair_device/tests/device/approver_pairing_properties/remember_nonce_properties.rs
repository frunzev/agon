use std::collections::BTreeSet;

use agon_modules::devices::{FINGERPRINT_WORD_COUNT, PAIRING_NONCE_LENGTH};
use proptest::prelude::*;
use proptest::test_runner::{Config, TestRunner};

use crate::pair_device::device::approver_pairing_properties::desk_cases::read_request_after_restart;
use crate::support::approver_pairing_properties::approver_desk::{
    DESK_CASES, NOT_STARTED_HERE, count_words, open_desk_or_panic,
    read_approver_words, read_joiner_words,
};
use crate::support::property_failure::fail;

const MOST_CODES: usize = 3;
const LARGEST_READS_BEFORE_RESTART: usize = 2;

#[test]
fn test_remember_nonce_property_each_code_reveals_a_fresh_nonce() {
    let desk = open_desk_or_panic();
    let mut runner = TestRunner::new(Config::with_cases(DESK_CASES));

    let outcome = runner.run(&(1..=MOST_CODES), |code_count| {
        let earlier_reveals = desk.server.list_revealed_nonces().len();
        for _ in 0..code_count {
            let joined = desk.start_and_join().map_err(fail)?;
            let approver_words =
                read_approver_words(&desk.approver, &joined.code)
                    .map_err(fail)?;
            let joiner_words =
                read_joiner_words(&joined.joiner).map_err(fail)?;
            let word_count = count_words(&approver_words);

            prop_assert_eq!(word_count, FINGERPRINT_WORD_COUNT);
            prop_assert_eq!(approver_words, joiner_words);
        }

        let revealed_nonces = desk.server.list_revealed_nonces();
        let case_reveals = &revealed_nonces[earlier_reveals..];
        let mut distinct_nonces = BTreeSet::new();
        for revealed_nonce in case_reveals {
            let nonce_length = revealed_nonce.as_array().map(Vec::len);
            prop_assert_eq!(nonce_length, Some(PAIRING_NONCE_LENGTH));
            distinct_nonces.insert(revealed_nonce.to_string());
        }
        prop_assert_eq!(case_reveals.len(), code_count);
        prop_assert_eq!(distinct_nonces.len(), code_count);
        Ok(())
    });

    assert!(outcome.is_ok(), "{outcome:?}");
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(DESK_CASES))]

    #[test]
    fn test_remember_nonce_property_a_restart_forgets_every_nonce(
        reads_before_restart in 0..=LARGEST_READS_BEFORE_RESTART,
    ) {
        let (_desk, read_after_restart) =
            read_request_after_restart(reads_before_restart)?;

        prop_assert_eq!(read_after_restart, Err(NOT_STARTED_HERE.to_owned()));
    }
}
