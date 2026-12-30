use std::fs::read_dir;
use std::os::unix::fs::symlink;

use proptest::prelude::*;

use crate::run_task::device::requirements::task_window_steps::{
    list_task_window_steps, load_task_window_feature,
};
use crate::support::error_description::describe;
use crate::support::requirements::scenario_variation::{
    ONE_TITLE, TITLE_PATTERN, distinct_values, run_varied_steps,
    vary_named_scenario,
};
use crate::support::requirements::task_window_file_steps::{
    read_heard_place, send_file,
};
use crate::support::requirements::task_window_world::TaskWindowWorld;

const PROPERTY_CASES: u32 = 1;
const TASK_TITLE: &str = "Fix login";
const FILES_FOLDER: &str = ".agon-files";
const RENAMED_WORK: &[&str] =
    &[TITLE_PATTERN, TITLE_PATTERN, "[a-z]{3,8}\\.txt"];

fn run_varied_scenario(
    scenario_name: &str,
    literals: &[&str],
    replacements: &[String],
) -> Result<(), String> {
    let feature = load_task_window_feature()?;
    let varied =
        vary_named_scenario(feature, scenario_name, literals, replacements)?;
    run_varied_steps(&varied, &list_task_window_steps())
}

fn send_through_link(file_name: &str) -> Result<(String, usize), String> {
    let elsewhere = tempfile::tempdir().map_err(describe)?;
    let mut world = TaskWindowWorld::default();
    world.start_working_agent(TASK_TITLE)?;
    let folder = world.agents.agent(TASK_TITLE)?.folder;
    symlink(elsewhere.path(), folder.join(FILES_FOLDER)).map_err(describe)?;

    send_file(&mut world, "see it", file_name)?;

    let place = read_heard_place(&mut world, file_name)?;
    let mut leaked_files = 0;
    for entry in read_dir(elsewhere.path()).map_err(describe)? {
        let folder = entry.map_err(describe)?.path();
        leaked_files += read_dir(folder).map_err(describe)?.count();
    }
    Ok((place, leaked_files))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROPERTY_CASES))]
    #[test]
    fn test_store_file_property_never_writes_outside_the_task(
        file_name in "[a-z]{1,8}\\.txt",
    ) {
        let (place, leaked_files) =
            send_through_link(&file_name).map_err(TestCaseError::fail)?;

        prop_assert!(place.starts_with("not available: "), "{place}");
        prop_assert_eq!(leaked_files, 0);
    }

    #[test]
    fn test_check_chat_holds_screenshot_property_holds_for_every_task(
        replacements in distinct_values(ONE_TITLE),
    ) {
        let outcome = run_varied_scenario(
            "A screenshot the agent takes reaches the chat by itself",
            &["Fix login"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_check_goes_on_with_file_property_holds_for_every_new_name(
        replacements in distinct_values(RENAMED_WORK),
    ) {
        let outcome = run_varied_scenario(
            "The agent goes on with its files after a new name",
            &["Fix login", "Repair login", "login.txt"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_check_own_command_ran_property_reaches_claude_code(
        replacements in distinct_values(ONE_TITLE),
    ) {
        let outcome = run_varied_scenario(
            "A slash command runs as that agent's own command \
             (Claude Code, /compact)",
            &["Fix login"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_check_own_command_ran_property_reaches_codex(
        replacements in distinct_values(ONE_TITLE),
    ) {
        let outcome = run_varied_scenario(
            "A slash command runs as that agent's own command (Codex, /diff)",
            &["Fix login"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_check_own_command_ran_property_reaches_gemini(
        replacements in distinct_values(ONE_TITLE),
    ) {
        let outcome = run_varied_scenario(
            "A slash command runs as that agent's own command \
             (Gemini CLI, /stats)",
            &["Fix login"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }
}
