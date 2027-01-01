use std::slice;

use agon_modules::agents::AgentPlace;
use agon_shared::content::hide_secrets;
use proptest::prelude::*;
use proptest::sample::select;

use crate::run_task::device::runner::changes::file_change_support::{
    DiffsOfCalls, announce_writes, finish_and_read_diffs, report_done,
    start_editing_agent, start_editing_agent_in,
};
use crate::support::runner::support::{TestResult, to_case_error};

const VERSION_CASES: u32 = 6;
const LARGEST_PATCH: usize = 64_000;
const LONG_LINE_LENGTH: usize = 60;
const FIRST_CALL: &str = "first";
const SECOND_CALL: &str = "second";

fn write_new_file(file_name: &str, content: &str) -> TestResult<DiffsOfCalls> {
    let path = format!("app/{file_name}");
    let mut agent = start_editing_agent(&[])?;
    announce_writes(&mut agent, FIRST_CALL, slice::from_ref(&path));
    agent.write_file(&path, content);
    report_done(&mut agent, FIRST_CALL);
    finish_and_read_diffs(&mut agent)
}

fn write_while_git_is_away(
    place: AgentPlace,
    file_name: &str,
) -> TestResult<DiffsOfCalls> {
    let path = format!("app/{file_name}");
    let mut agent = start_editing_agent_in(place, &[])?;
    announce_writes(&mut agent, FIRST_CALL, slice::from_ref(&path));
    agent.write_file(&path, "new\n");
    agent.run_shell("mv app/.git kept-git");
    report_done(&mut agent, FIRST_CALL);
    agent.run_shell("mv kept-git app/.git");
    announce_writes(&mut agent, SECOND_CALL, &[path]);
    report_done(&mut agent, SECOND_CALL);
    finish_and_read_diffs(&mut agent)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(VERSION_CASES))]

    #[test]
    fn test_describe_change_property_patches_are_whole_or_left_out(
        file_name in "[a-z]{1,8}\\.txt",
        line_count in prop_oneof![900_usize..1000, 1100_usize..1200],
    ) {
        let line = "a".repeat(LONG_LINE_LENGTH);
        let content = format!("{line}\n").repeat(line_count);

        let diffs_of_calls =
            write_new_file(&file_name, &content).map_err(to_case_error)?;

        let diffs = &diffs_of_calls[FIRST_CALL];
        prop_assert_eq!(diffs.len(), 1);
        let patch = &diffs[0].patch;
        let fits = content.len() + line_count <= LARGEST_PATCH;
        let shown_lines = if fits { line_count } else { 0 };
        prop_assert!(patch.chars().count() <= LARGEST_PATCH);
        prop_assert_eq!(patch.matches(&line).count(), shown_lines);
        prop_assert_eq!(patch.is_empty(), !fits);
    }

    #[test]
    fn test_describe_change_property_patches_never_show_a_secret(
        file_name in "[a-z]{1,8}\\.txt",
        ending in "[a-zA-Z0-9]{20,40}",
    ) {
        let secret = format!("ghp_{ending}");
        let content = format!("token = {secret}\n");

        let diffs_of_calls =
            write_new_file(&file_name, &content).map_err(to_case_error)?;

        let diffs = &diffs_of_calls[FIRST_CALL];
        prop_assert_eq!(diffs.len(), 1);
        prop_assert!(!diffs[0].patch.contains(&secret));
        prop_assert!(diffs[0].patch.contains(&hide_secrets(&secret)));
    }

    #[test]
    fn test_keep_hunks_property_an_empty_new_file_has_an_empty_patch(
        file_name in "[a-z]{1,8}\\.txt",
    ) {
        let diffs_of_calls =
            write_new_file(&file_name, "").map_err(to_case_error)?;

        let diffs = &diffs_of_calls[FIRST_CALL];
        prop_assert_eq!(diffs.len(), 1);
        prop_assert!(diffs[0].patch.is_empty());
    }

    #[test]
    fn test_attach_file_diffs_property_a_failed_comparison_is_made_up_later(
        file_name in "[a-z]{1,8}\\.txt",
        place in select(vec![AgentPlace::Container, AgentPlace::LocalProcess]),
    ) {
        let diffs_of_calls = write_while_git_is_away(place, &file_name)
            .map_err(to_case_error)?;

        let shown_path = format!("app/{file_name}");
        prop_assert!(diffs_of_calls[FIRST_CALL].is_empty());
        prop_assert_eq!(diffs_of_calls[SECOND_CALL].len(), 1);
        prop_assert_eq!(&diffs_of_calls[SECOND_CALL][0].path, &shown_path);
    }
}
