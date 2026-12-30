use std::path::PathBuf;

use agon_modules::devices::describe_setup_code;
use proptest::prelude::*;

use crate::started_program::{SAVED_CODE_LINE_START, SHOWN_CODE_LINE_START};

const CODE_PATTERN: &str = "[0-9A-HJKMNP-TV-Z]{5}(-[0-9A-HJKMNP-TV-Z]{5}){3}";
const PATH_PATTERN: &str = "(/[a-z]{1,12}){1,4}/setup-code";

proptest! {
    #[test]
    fn test_describe_setup_code_property_only_a_terminal_shows_the_code(
        setup_code in CODE_PATTERN,
        saved_in in PATH_PATTERN,
    ) {
        let path = PathBuf::from(&saved_in);

        let on_terminal = describe_setup_code(&setup_code, &path, true);
        let in_a_log = describe_setup_code(&setup_code, &path, false);

        let shown_line = format!("{SHOWN_CODE_LINE_START}{setup_code}");
        let saved_line = format!("{SAVED_CODE_LINE_START}{saved_in}");
        prop_assert_eq!(on_terminal, shown_line);
        prop_assert_eq!(in_a_log, saved_line);
    }
}
