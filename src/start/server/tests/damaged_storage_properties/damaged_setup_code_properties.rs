use std::fs;

use agon_shared::answering::ServerError;
use proptest::prelude::*;

use crate::storage_desk::{fail, open_storage_desk};

const SETUP_CODE_FILE_NAME: &str = "setup-code";
const SETUP_CODE_CASES: u32 = 6;
const MALFORMED_CODE_PATTERN: &str =
    "[0-9A-Z]{0,11}|[0-9A-Z]{13,19}|[0-9A-Z]{21,30}|[!-,]{20}";
const EARLIER_CODE_PATTERN: &str = "[0-9A-Za-z]{12}";

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SETUP_CODE_CASES))]

    #[test]
    fn test_load_setup_code_property_a_malformed_code_is_named_and_kept(
        malformed_code in MALFORMED_CODE_PATTERN,
    ) {
        let desk = open_storage_desk()?;
        desk.write_file(SETUP_CODE_FILE_NAME, malformed_code.as_bytes())?;

        let refusal = desk.storage.load_setup_code().err();
        let code_after =
            fs::read_to_string(desk.path_of(SETUP_CODE_FILE_NAME))
                .map_err(fail)?;

        let expected = ServerError::Storage(
            "the saved setup code is malformed".to_owned(),
        );
        prop_assert_eq!(refusal, Some(expected));
        prop_assert_eq!(code_after, malformed_code);
    }

    #[test]
    fn test_load_setup_code_property_an_earlier_code_no_longer_counts(
        earlier_code in EARLIER_CODE_PATTERN,
    ) {
        let desk = open_storage_desk()?;
        desk.write_file(SETUP_CODE_FILE_NAME, earlier_code.as_bytes())?;

        let loaded = desk.storage.load_setup_code().map_err(fail)?;

        prop_assert!(loaded.is_none());
    }
}
