use agon_modules::devices::{ComputerPermission, NodeError};
use agon_modules::tasks::{RunnerMessage, TerminalPlace};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::test_runner::TestRunner;
use tempfile::TempDir;

use crate::device::runner_host_properties::chat_watch_desk::open_chat_watch_desk;
use crate::support::error_description::describe;
use crate::support::property_failure::fail;
use crate::support::runner_bridge_properties::shell_desk::{
    FIRST_RUN_NUMBER, ShellDesk, describe_opening, rerun_with_home,
};
use crate::support::test_rerun::is_rerun;

const CHOICE_TEST_NAME: &str = concat!(
    "use_terminal::device::runner_bridge_properties::",
    "terminal_switch_properties::",
    "test_serve_terminal_property_only_an_allowed_home_folder_opens",
);
const CLOSING_TEST_NAME: &str = concat!(
    "use_terminal::device::runner_bridge_properties::",
    "terminal_switch_properties::",
    "test_wait_for_lost_trust_property_switching_off_closes_a_terminal",
);
const DESK_CASES: u32 = 2;
const MOST_CHOICES: usize = 5;
const WORKSPACE_NAME: &str = "studio";
const FIRST_MESSAGE: &str = "Fix the login";

fn refuse_by_switch() -> RunnerMessage {
    RunnerMessage::Refused {
        reason: NodeError::TerminalNotAllowed.to_string(),
    }
}

fn check_choices(choices: &[bool]) -> Result<(), TestCaseError> {
    let desk = ShellDesk::start().map_err(fail)?;
    for allowed in choices {
        desk.choose_terminals(*allowed).map_err(fail)?;
        let at_home = desk
            .read_opening_answer(TerminalPlace::HomeFolder)
            .map_err(fail)?;
        let in_task = desk
            .read_opening_answer(desk.place_of_run(FIRST_RUN_NUMBER))
            .map_err(fail)?;

        let expected = if *allowed {
            RunnerMessage::Accepted
        } else {
            refuse_by_switch()
        };
        prop_assert_eq!(at_home, expected);
        prop_assert_eq!(in_task, RunnerMessage::Accepted);
    }
    Ok(())
}

#[test]
fn test_serve_terminal_property_only_an_allowed_home_folder_opens()
-> Result<(), String> {
    if !is_rerun() {
        let home = TempDir::new().map_err(describe)?;
        rerun_with_home(home.path(), CHOICE_TEST_NAME)?;
        return Ok(());
    }

    let mut runner = TestRunner::new(ProptestConfig::with_cases(DESK_CASES));
    runner
        .run(&vec(any::<bool>(), 1..MOST_CHOICES), |choices| {
            check_choices(&choices)
        })
        .map_err(describe)
}

#[test]
fn test_wait_for_lost_trust_property_switching_off_closes_a_terminal()
-> Result<(), String> {
    if !is_rerun() {
        let home = TempDir::new().map_err(describe)?;
        rerun_with_home(home.path(), CLOSING_TEST_NAME)?;
        return Ok(());
    }

    let desk = open_chat_watch_desk(WORKSPACE_NAME, FIRST_MESSAGE)?;
    let runner_files = desk.runner_device.open_files()?;
    let choose = |allowed| {
        runner_files
            .choose_permission(ComputerPermission::OpenTerminals, allowed)
            .map_err(describe)
    };
    let opening = describe_opening(TerminalPlace::HomeFolder);
    for is_server_away in [false, true] {
        choose(true)?;
        let last_word = desk.hear_last_word_after(&opening, || {
            if is_server_away {
                desk.computer.server.stop()?;
            }
            choose(false)
        })?;
        assert_eq!(last_word, refuse_by_switch());
    }
    Ok(())
}
