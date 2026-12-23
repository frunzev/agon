use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use orchestration_hub::command_specification::CommandSpecification;
use orchestration_hub::process_supervisor::ProcessExit;
use proptest::collection::btree_map;
use proptest::prelude::*;

use crate::process_and_cover_properties::process_support::{
    CaseOutcome, shell_command,
};
use crate::process_and_cover_properties::target_folders::{
    create_target_folder, fail_with,
};

pub type CommandRun = Result<(Vec<String>, ProcessExit), TestCaseError>;
pub type CommandRunner = fn(&CommandSpecification) -> CommandRun;

pub const PRINT_EACH_VARIABLE: &str =
    "for name in \"$@\"; do printf '%s\\n' \"$(printenv \"$name\")\"; done";
const PRINT_EACH_ARGUMENT: &str =
    "for argument in \"$@\"; do printf '%s\\n' \"$argument\"; done";
const PRINT_WORKING_DIRECTORY: &str = "pwd -P";

pub fn any_variables() -> impl Strategy<Value = BTreeMap<String, String>> {
    btree_map(
        "AGON_TEST_[A-Z0-9_]{1,10}",
        "[a-zA-Z0-9é /:=._-]{0,20}",
        0..5,
    )
}

pub fn create_folder_in(
    root: &Path,
    folder_name: &str,
) -> Result<PathBuf, TestCaseError> {
    let folder = root.join(folder_name);
    fs::create_dir_all(&folder).map_err(|problem| fail_with(&problem))?;
    Ok(folder)
}

pub fn print_folder_command(folder: &Path) -> CommandSpecification {
    CommandSpecification {
        working_directory: Some(folder.to_path_buf()),
        ..shell_command(PRINT_WORKING_DIRECTORY, &[])
    }
}

pub fn expect_printed_folder(lines: &[String], folder: &Path) -> CaseOutcome {
    let real_folder = folder
        .canonicalize()
        .map_err(|problem| fail_with(&problem))?;
    prop_assert_eq!(lines, [real_folder.display().to_string()]);
    Ok(())
}

pub fn expect_run_in_working_folder(
    run: CommandRunner,
    folder_name: &str,
) -> CaseOutcome {
    let root = create_target_folder()?;
    let folder = create_folder_in(root.path(), folder_name)?;

    let (lines, exit) = run(&print_folder_command(&folder))?;

    expect_printed_folder(&lines, &folder)?;
    prop_assert_eq!(exit, ProcessExit::Succeeded);
    Ok(())
}

pub fn expect_unchanged_arguments(
    run: CommandRunner,
    arguments: &[String],
) -> CaseOutcome {
    let (lines, exit) = run(&shell_command(PRINT_EACH_ARGUMENT, arguments))?;

    prop_assert_eq!(lines, arguments);
    prop_assert_eq!(exit, ProcessExit::Succeeded);
    Ok(())
}

pub fn expect_every_variable(
    run: CommandRunner,
    variables: &BTreeMap<String, String>,
) -> CaseOutcome {
    let names: Vec<String> = variables.keys().cloned().collect();
    let mut command = shell_command(PRINT_EACH_VARIABLE, &names);
    command.environment.clone_from(variables);

    let (lines, _exit) = run(&command)?;

    let values: Vec<String> = variables.values().cloned().collect();
    prop_assert_eq!(lines, values);
    Ok(())
}
