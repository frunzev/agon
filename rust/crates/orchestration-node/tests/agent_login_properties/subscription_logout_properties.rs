use std::fs::{self, Permissions};
use std::ops::Range;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use orchestration_core::workflow::AgentKind;
use orchestration_hub::agent_command::{
    CLAUDE_PROGRAM, CODEX_PROGRAM, GEMINI_PROGRAM,
};
use proptest::prelude::*;
use tempfile::TempDir;

use crate::agent_login_properties::{
    made_up_folders::{AGENTS, MadeUpFolders},
    subscription_folder_properties::write_gemini_login,
};
use crate::runner_bridge_properties::shell_desk::rerun_with_programs;
use crate::support::test_device::fail;
use crate::support::test_rerun::is_rerun;

const TEST_NAME: &str = concat!(
    "agent_login_properties::subscription_logout_properties::",
    "test_remove_property_every_login_ends_before_its_folder_goes",
);
const PROGRAMS: [&str; 3] = [CLAUDE_PROGRAM, CODEX_PROGRAM, GEMINI_PROGRAM];
const EXECUTABLE_MODE: u32 = 0o755;
const STAND_IN_SCRIPT: &str =
    "#!/bin/sh\necho \"${0##*/} $*\" >> \"$HOME/asked\"\n";
const ASKED_FILE_NAME: &str = "asked";
const LOGOUTS: [&str; 2] = ["claude auth logout", "codex logout"];
const NUMBERS: Range<u32> = 2..4;

fn install_stand_in(program_path: &Path) -> Result<(), TestCaseError> {
    fs::write(program_path, STAND_IN_SCRIPT).map_err(fail)?;
    let executable = Permissions::from_mode(EXECUTABLE_MODE);
    fs::set_permissions(program_path, executable).map_err(fail)
}

fn remove_logged_in(
    agent: AgentKind,
    number: u32,
) -> Result<(), TestCaseError> {
    let made_up = MadeUpFolders::new()?;
    let subscription = made_up.finish_login(agent, number)?;
    let folder = made_up.locate(subscription);
    write_gemini_login(&folder)?;

    made_up.folders.remove(subscription).map_err(fail)?;

    prop_assert!(!folder.exists());
    Ok(())
}

#[test]
fn test_remove_property_every_login_ends_before_its_folder_goes()
-> Result<(), TestCaseError> {
    if is_rerun() {
        for agent in AGENTS {
            for number in NUMBERS {
                remove_logged_in(agent, number)?;
            }
        }
        return Ok(());
    }

    let home = TempDir::new().map_err(fail)?;
    for program in PROGRAMS {
        install_stand_in(&home.path().join(program))?;
    }
    rerun_with_programs(home.path(), TEST_NAME).map_err(fail)?;

    let asked_path = home.path().join(ASKED_FILE_NAME);
    let asked = fs::read_to_string(asked_path).map_err(fail)?;
    for logout in LOGOUTS {
        let times = asked.lines().filter(|line| *line == logout).count();
        assert_eq!(times, NUMBERS.len(), "{logout}: {asked}");
    }
    Ok(())
}
