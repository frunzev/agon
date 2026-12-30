use std::fs;

use agon_modules::devices::NodeError;
use agon_modules::tasks::{RunnerMessage, TerminalPlace};
use agon_shared::ids::TaskId;
use proptest::prelude::*;
use proptest::test_runner::{TestCaseError, TestRunner};
use tempfile::TempDir;
use uuid::Uuid;

use crate::support::error_description::describe;
use crate::support::property_failure::fail;
use crate::support::runner_bridge_properties::shell_desk::{
    FIRST_RUN_NUMBER, ShellDesk, rerun_with_shell, rerun_without_shell,
};
use crate::support::test_rerun::is_rerun;

const SHELL_TEST_NAME: &str = concat!(
    "use_terminal::device::runner_bridge_properties::",
    "shell_opening_properties::",
    "test_refuse_shell_property_a_shell_that_cannot_start_says_why",
);
const GUARDED_TEST_NAME: &str = concat!(
    "use_terminal::device::runner_bridge_properties::",
    "shell_opening_properties::",
    "test_describe_guarded_shell_property_a_missing_shell_says_why",
);
const FALLBACK_TEST_NAME: &str = concat!(
    "use_terminal::device::runner_bridge_properties::",
    "shell_opening_properties::",
    "test_describe_local_shell_property_an_unnamed_shell_still_opens",
);
const PLACE_CASES: u32 = 1;
const PLAIN_FILE_NAME: &str = "plain-file";
const MISSING_FILE_NAME: &str = "missing-file";
const NOT_STARTED_START: &str = "the shell did not start: ";
const UNREADABLE_FOLDER_START: &str = "could not use the data directory: ";

fn read_refusal(
    desk: &ShellDesk,
    place: TerminalPlace,
) -> Result<String, String> {
    match desk.read_opening_answer(place)? {
        RunnerMessage::Refused { reason } => Ok(reason),
        answer => Err(format!("the terminal was not refused: {answer:?}")),
    }
}

fn list_shell_places(desk: &ShellDesk) -> [TerminalPlace; 2] {
    [
        TerminalPlace::HomeFolder,
        desk.place_of_run(FIRST_RUN_NUMBER),
    ]
}

fn check_refusal_says_why(
    desk: &ShellDesk,
    place: TerminalPlace,
) -> Result<(), String> {
    let refusal = read_refusal(desk, place)?;
    let reason = refusal.strip_prefix(NOT_STARTED_START);
    assert!(reason.is_some_and(|reason| !reason.is_empty()));
    Ok(())
}

fn check_folder_is_gone(
    desk: &ShellDesk,
    place: TerminalPlace,
) -> Result<(), TestCaseError> {
    let refusal = read_refusal(desk, place).map_err(fail)?;
    prop_assert_eq!(refusal, NodeError::TaskFolderGone.to_string());
    Ok(())
}

#[test]
fn test_refuse_shell_property_a_shell_that_cannot_start_says_why()
-> Result<(), String> {
    if is_rerun() {
        let desk = ShellDesk::start()?;
        return check_refusal_says_why(&desk, TerminalPlace::HomeFolder);
    }

    let home = TempDir::new().map_err(describe)?;
    let plain_file = home.path().join(PLAIN_FILE_NAME);
    fs::write(&plain_file, "").map_err(describe)?;
    let missing_file = home.path().join(MISSING_FILE_NAME);
    for shell in [plain_file, missing_file] {
        rerun_with_shell(home.path(), &shell, SHELL_TEST_NAME)?;
    }
    Ok(())
}

#[test]
fn test_describe_guarded_shell_property_a_missing_shell_says_why()
-> Result<(), String> {
    if is_rerun() {
        let desk = ShellDesk::start()?;
        let place = desk.place_of_run(FIRST_RUN_NUMBER);
        return check_refusal_says_why(&desk, place);
    }

    let home = TempDir::new().map_err(describe)?;
    let missing_file = home.path().join(MISSING_FILE_NAME);
    rerun_with_shell(home.path(), &missing_file, GUARDED_TEST_NAME)
        .map(|_output| ())
}

#[test]
fn test_describe_local_shell_property_an_unnamed_shell_still_opens()
-> Result<(), String> {
    if is_rerun() {
        let desk = ShellDesk::start()?;
        for place in list_shell_places(&desk) {
            let answer = desk.read_opening_answer(place)?;
            assert_eq!(answer, RunnerMessage::Accepted);
        }
        return Ok(());
    }

    let home = TempDir::new().map_err(describe)?;
    rerun_without_shell(home.path(), FALLBACK_TEST_NAME).map(|_output| ())
}

#[test]
fn test_find_run_folder_property_only_the_folder_of_the_run_counts()
-> Result<(), String> {
    let desk = ShellDesk::start()?;
    let other_places = prop_oneof![
        (FIRST_RUN_NUMBER + 1..=u32::MAX)
            .prop_map(|run_number| desk.place_of_run(run_number)),
        (any::<u128>(), any::<u32>()).prop_map(|(task_number, run_number)| {
            TerminalPlace::TaskFolder {
                task_id: TaskId(Uuid::from_u128(task_number)),
                run_number,
            }
        }),
    ];

    TestRunner::new(ProptestConfig::with_cases(PLACE_CASES))
        .run(&other_places, |place| check_folder_is_gone(&desk, place))
        .map_err(describe)
}

#[test]
fn test_find_run_folder_property_unusable_worktrees_open_nothing()
-> Result<(), String> {
    let desk = ShellDesk::start()?;
    let place = desk.place_of_run(FIRST_RUN_NUMBER);
    let worktrees = desk.worktrees_folder();

    fs::remove_dir_all(&worktrees).map_err(describe)?;
    let missing = read_refusal(&desk, place)?;
    fs::write(&worktrees, "").map_err(describe)?;
    let not_a_folder = read_refusal(&desk, place)?;

    assert_eq!(missing, NodeError::TaskFolderGone.to_string());
    let is_unreadable = not_a_folder.starts_with(UNREADABLE_FOLDER_START);
    assert!(is_unreadable, "{not_a_folder}");
    Ok(())
}
