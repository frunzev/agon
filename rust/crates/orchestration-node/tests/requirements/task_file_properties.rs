use proptest::prelude::*;

use crate::project_files_properties::run_varied;

const CASES: u32 = 2;
const NO_SHRINKING: u32 = 0;
const FILE_PATTERN: &str = "[a-z]{3,8}/[a-z]{3,8}\\.rs";
const OUTSIDE_PATTERN: &str = "~/\\.[a-z]{3,8}/[a-z]{3,8}";

proptest! {
    #![proptest_config(ProptestConfig {
        cases: CASES,
        max_shrink_iters: NO_SHRINKING,
        ..ProptestConfig::default()
    })]

    #[test]
    fn test_open_file_from_task_property_shows_any_change(
        path in FILE_PATTERN,
    ) {
        let outcome = run_varied(
            "The task's files show the agent's changes",
            &["src/login.rs"],
            &[path],
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_ask_for_login_code_property_opens_any_file(
        path in FILE_PATTERN,
    ) {
        let outcome = run_varied(
            "The agent finds the file the user describes",
            &["src/login.rs"],
            &[path],
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_ask_for_named_file_property_shows_the_task_branch(
        path in FILE_PATTERN,
    ) {
        let outcome = run_varied(
            "The agent opens the file as it is on the task's branch",
            &["src/login.rs"],
            &[path],
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_ask_for_named_file_property_opens_nothing_outside(
        path in OUTSIDE_PATTERN,
    ) {
        let outcome = run_varied(
            "The agent cannot open a file outside the project",
            &["~/.ssh/id_ed25519"],
            &[path],
        );
        prop_assert_eq!(outcome, Ok(()));
    }
}
