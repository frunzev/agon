use std::fs;
use std::net::TcpListener;

use proptest::prelude::*;
use tempfile::TempDir;

use crate::started_program::{
    SAVED_CODE_LINE_START, SETUP_CODE_FILE_NAME, server_program,
    server_program_on,
};

const PROGRAM_CASES: u32 = 4;
const ANY_FREE_PORT: &str = "127.0.0.1:0";
const FAILURE_LINE_START: &str = "orchestration server could not start: ";
const UNKNOWN_OPTION_PATTERN: &str = "--unknown-[a-z]{1,12}";
const MOST_RESTARTS: usize = 2;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROGRAM_CASES))]

    #[test]
    fn test_main_property_an_unknown_option_is_named_and_fails(
        option in UNKNOWN_OPTION_PATTERN,
        option_value in "[a-z]{1,12}",
    ) {
        let ended = server_program().args([&option, &option_value]).output()?;

        let shown_text = String::from_utf8(ended.stderr)?;
        let expected =
            format!("{FAILURE_LINE_START}{option} is not a known option\n");
        prop_assert!(!ended.status.success());
        prop_assert_eq!(shown_text, expected);
    }

    #[test]
    fn test_serve_property_a_taken_port_fails_and_keeps_the_setup_code(
        restart_count in 1..=MOST_RESTARTS,
    ) {
        let occupant = TcpListener::bind(ANY_FREE_PORT)?;
        let taken_address = occupant.local_addr()?.to_string();
        let directory = TempDir::new()?;

        let first =
            server_program_on(&taken_address, directory.path()).output()?;
        let code_path = directory.path().join(SETUP_CODE_FILE_NAME);
        let saved_code = fs::read_to_string(&code_path)?;

        let first_text = String::from_utf8(first.stderr)?;
        let saved_line =
            format!("{SAVED_CODE_LINE_START}{}\n", code_path.display());
        prop_assert!(!first.status.success());
        prop_assert!(first_text.starts_with(&saved_line), "{first_text}");
        prop_assert!(!first_text.contains(&saved_code), "{first_text}");
        prop_assert!(first_text.contains(FAILURE_LINE_START), "{first_text}");
        for _restart in 0..restart_count {
            let again = server_program_on(&taken_address, directory.path())
                .output()?;
            let again_text = String::from_utf8(again.stderr)?;
            prop_assert!(!again.status.success());
            prop_assert!(!again_text.contains(&saved_code));
        }
    }
}
