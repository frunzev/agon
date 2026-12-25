use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;

use orchestration_core::terminal_screen::TerminalSize;
use orchestration_hub::interactive_terminal::start_interactive_terminal;
use orchestration_hub::process_supervisor::{SupervisorError, start_process};
use proptest::prelude::*;

use crate::process_and_cover_properties::command_run_checks::{
    create_folder_in, expect_printed_folder, print_folder_command,
};
use crate::process_and_cover_properties::process_support::{
    CaseOutcome, finish_within_time_limit, read_every_line,
};
use crate::process_and_cover_properties::target_folders::{
    create_target_folder, fail_with,
};

const WAITING_OUTPUT_LIMIT: usize = 64;
const FOLDER_CASES: u32 = 6;
const TERMINAL_SIZE: TerminalSize = TerminalSize {
    columns: 80,
    rows: 24,
};

fn refuses_to_start_in(folder: &Path) -> CaseOutcome {
    let command = print_folder_command(folder);
    let shown_folder = folder.display().to_string();

    let piped_by_terminal = start_process(&command);
    let interactive = start_interactive_terminal(
        &command,
        TERMINAL_SIZE,
        WAITING_OUTPUT_LIMIT,
    );

    let Err(SupervisorError::StartProcess { reason, .. }) = piped_by_terminal
    else {
        return Err(TestCaseError::fail("the terminal process started"));
    };
    prop_assert!(reason.contains(&shown_folder), "{reason}");
    let is_refused =
        matches!(interactive, Err(SupervisorError::StartProcess { .. }));
    prop_assert!(is_refused, "the interactive terminal started");
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(FOLDER_CASES))]

    #[test]
    fn test_ensure_working_folder_exists_property_refuses_missing_folders(
        missing_name in "[a-zA-Z0-9é _-]{1,12}",
    ) {
        finish_within_time_limit(move || -> CaseOutcome {
            let root = create_target_folder()?;

            refuses_to_start_in(&root.path().join(missing_name))
        })?;
    }

    #[test]
    fn test_ensure_working_folder_exists_property_refuses_a_file(
        file_name in "[a-zA-Z0-9é _-]{1,12}",
    ) {
        finish_within_time_limit(move || -> CaseOutcome {
            let root = create_target_folder()?;
            let file = root.path().join(file_name);
            fs::write(&file, "not a folder")
                .map_err(|problem| fail_with(&problem))?;

            refuses_to_start_in(&file)
        })?;
    }

    #[test]
    fn test_ensure_working_folder_exists_property_follows_folder_links(
        folder_name in "[a-zA-Z0-9é _-]{1,12}",
    ) {
        finish_within_time_limit(move || -> CaseOutcome {
            let root = create_target_folder()?;
            let folder = create_folder_in(root.path(), &folder_name)?;
            let link = root.path().join(format!("link to {folder_name}"));
            symlink(&folder, &link).map_err(|problem| fail_with(&problem))?;

            let mut process = start_process(&print_folder_command(&link))
                .map_err(|problem| fail_with(&problem))?;
            let lines = read_every_line(&mut process);

            expect_printed_folder(&lines, &folder)
        })?;
    }
}
