use std::env;
use std::fs;
use std::path::PathBuf;

use agon_modules::tasks::{TerminalPlace, TerminalRequest};
use proptest::prelude::*;
use proptest::test_runner::{TestCaseError, TestRunner};
use tempfile::TempDir;

use crate::support::error_description::describe;
use crate::support::property_failure::fail;
use crate::support::runner_bridge_properties::shell_desk::{
    FIRST_RUN_NUMBER, ShellDesk, rerun_with_home,
};
use crate::support::test_rerun::is_rerun;
use crate::use_terminal::device::runner_bridge_properties::shell_typing::{
    read_until_shown, send_request,
};

const TEST_NAME: &str = concat!(
    "use_terminal::device::runner_bridge_properties::",
    "shell_guard_properties::",
    "test_guard_task_shell_property_only_files_of_the_task_are_read",
);
const GUARD_CASES: u32 = 2;
const PROTECTED_FILE_NAME: &str = "protected.txt";
const NEIGHBOUR_FOLDER_NAME: &str = "neighbour";
const COMMAND_SEPARATOR: &str = "; ";
const LAST_COMMAND: &str = "echo \"finished $((40 + 2))\"";
const LAST_OUTPUT: &str = "finished 42";

#[derive(Debug)]
struct SampleFiles {
    hidden: [PathBuf; 3],
    own: PathBuf,
}

impl SampleFiles {
    fn write(
        desk: &ShellDesk,
        file_name: &str,
        private_text: &str,
        own_text: &str,
    ) -> Result<Self, String> {
        let home = env::home_dir().ok_or("there is no home folder")?;
        let neighbour = desk.worktrees_folder().join(NEIGHBOUR_FOLDER_NAME);
        fs::create_dir_all(&neighbour).map_err(describe)?;
        let hidden = [
            home.join(file_name),
            neighbour.join(file_name),
            desk.task_folder().join(PROTECTED_FILE_NAME),
        ];
        for hidden_file in &hidden {
            fs::write(hidden_file, private_text).map_err(describe)?;
        }
        let own = desk.task_folder().join(file_name);
        fs::write(&own, own_text).map_err(describe)?;
        Ok(Self { hidden, own })
    }
}

async fn show_files(
    desk: &ShellDesk,
    place: TerminalPlace,
    files: &[&PathBuf],
) -> Result<String, String> {
    let mut commands = Vec::new();
    for file in files {
        commands.push(format!("cat '{}'", file.display()));
    }
    commands.push(LAST_COMMAND.to_owned());
    let keys = format!("{}\r", commands.join(COMMAND_SEPARATOR));

    let mut link = desk.open_shell_in(place).await?;
    send_request(&mut link.sender, TerminalRequest::TypeKeys { keys }).await?;
    read_until_shown(&mut link.receiver, LAST_OUTPUT).await
}

fn check_shown_files(
    desk: &ShellDesk,
    file_name: &str,
    private_text: &str,
    own_text: &str,
) -> Result<(), TestCaseError> {
    let files = SampleFiles::write(desk, file_name, private_text, own_text)
        .map_err(fail)?;
    let [home_file, neighbour_file, protected_file] = &files.hidden;
    let every_file = [home_file, neighbour_file, protected_file, &files.own];
    let task_place = desk.place_of_run(FIRST_RUN_NUMBER);

    let task_shell = show_files(desk, task_place, &every_file);
    let shown = desk.block_in_time(task_shell).map_err(fail)?;
    prop_assert!(!shown.contains(private_text), "{}", shown);
    prop_assert!(shown.contains(own_text), "{}", shown);

    let home_shell =
        show_files(desk, TerminalPlace::HomeFolder, &every_file[..1]);
    let shown = desk.block_in_time(home_shell).map_err(fail)?;
    prop_assert!(shown.contains(private_text), "{}", shown);
    Ok(())
}

#[test]
fn test_guard_task_shell_property_only_files_of_the_task_are_read()
-> Result<(), String> {
    if !is_rerun() {
        let home = TempDir::new().map_err(describe)?;
        return rerun_with_home(home.path(), TEST_NAME).map(|_output| ());
    }

    let desk = ShellDesk::start()?;
    desk.protect_file(PROTECTED_FILE_NAME)?;
    let samples = ("[a-z]{4,10}", "[A-Z]{12}", "[0-9]{12}");
    TestRunner::new(ProptestConfig::with_cases(GUARD_CASES))
        .run(&samples, |(file_name, private_text, own_text)| {
            check_shown_files(&desk, &file_name, &private_text, &own_text)
        })
        .map_err(describe)
}
