#[path = "local_process_guard_properties/mod.rs"]
mod local_process_guard_properties;
#[path = "restricted_rerun/mod.rs"]
mod restricted_rerun;
#[path = "shell_support/mod.rs"]
mod shell_support;

use std::collections::BTreeMap;
use std::error::Error;
use std::fs::File;

use orchestration_core::terminal_screen::TerminalSize;
use orchestration_hub::command_specification::CommandSpecification;
use orchestration_hub::interactive_terminal::start_interactive_terminal;
use orchestration_hub::process_supervisor::{SupervisorError, start_process};
use restricted_rerun::{is_restricted, rerun_restricted};
use shell_support::shell_command;

const WAITING_OUTPUT_LIMIT: usize = 64;
type TestResult = Result<(), Box<dyn Error>>;
type StartOutcome = Result<(), SupervisorError>;

const SHELL: &str = "/bin/sh";
const LIMIT_OPEN_FILES: &str = "ulimit -n 64; exec \"$0\" \"$@\"";
const EMPTY_DEVICE: &str = "/dev/null";
const MOST_SPARE_HANDLES: usize = 24;
const TERMINAL_SIZE: TerminalSize = TerminalSize {
    columns: 80,
    rows: 24,
};

fn take_every_handle() -> Vec<File> {
    let mut handles = Vec::new();
    while let Ok(handle) = File::open(EMPTY_DEVICE) {
        handles.push(handle);
    }
    handles
}

fn start_with_spare_handles(
    spare_count: usize,
    start: fn(&CommandSpecification) -> StartOutcome,
) -> StartOutcome {
    let command = shell_command("exit 0", &[], BTreeMap::new(), None);
    let mut handles = take_every_handle();
    handles.truncate(handles.len().saturating_sub(spare_count));
    start(&command)
}

fn run_in_plain_terminal(command: &CommandSpecification) -> StartOutcome {
    let mut process = start_process(command)?;
    process.wait_for_exit()?;
    Ok(())
}

fn run_in_interactive_terminal(
    command: &CommandSpecification,
) -> StartOutcome {
    let mut terminal = start_interactive_terminal(
        command,
        TERMINAL_SIZE,
        WAITING_OUTPUT_LIMIT,
    )?;
    terminal.process.wait_for_exit()?;
    Ok(())
}

fn check_every_shortage(start: fn(&CommandSpecification) -> StartOutcome) {
    let without_handles = start_with_spare_handles(0, start);
    assert!(
        matches!(without_handles, Err(SupervisorError::OpenTerminal(_))),
        "{without_handles:?}"
    );

    for spare_count in 1..MOST_SPARE_HANDLES {
        let outcome = start_with_spare_handles(spare_count, start);
        let is_defined = matches!(
            outcome,
            Ok(())
                | Err(SupervisorError::OpenTerminal(_)
                    | SupervisorError::ReadOutput(_)
                    | SupervisorError::StartProcess { .. })
        );
        assert!(is_defined, "{spare_count} spare handles: {outcome:?}");
    }

    let with_enough = start_with_spare_handles(MOST_SPARE_HANDLES, start);
    assert!(with_enough.is_ok(), "{with_enough:?}");
}

#[test]
fn test_start_process_property_too_few_handles_give_a_defined_error()
-> TestResult {
    if is_restricted() {
        check_every_shortage(run_in_plain_terminal);
        return Ok(());
    }
    rerun_restricted(
        SHELL,
        &["-c", LIMIT_OPEN_FILES],
        "test_start_process_property_too_few_handles_give_a_defined_error",
    )
}

#[test]
fn test_start_interactive_terminal_property_too_few_handles_are_an_error()
-> TestResult {
    if is_restricted() {
        check_every_shortage(run_in_interactive_terminal);
        return Ok(());
    }
    rerun_restricted(
        SHELL,
        &["-c", LIMIT_OPEN_FILES],
        "test_start_interactive_terminal_property_too_few_handles_are_an_error",
    )
}

#[cfg(target_os = "macos")]
mod denied_power_control {
    use orchestration_hub::run_activity::{RunActivity, SleepPrevention};

    use crate::TestResult;
    use crate::restricted_rerun::{denied_power_control, is_restricted};

    #[test]
    fn test_prevent_sleep_property_a_run_starts_even_if_the_mac_may_sleep()
    -> TestResult {
        if !is_restricted() {
            return denied_power_control::rerun_without_power_control(
                "denied_power_control::\
                 test_prevent_sleep_property_\
                 a_run_starts_even_if_the_mac_may_sleep",
            );
        }
        let mut activity = RunActivity::new(1);

        activity.start_run()?;

        assert_eq!(activity.slots().busy_slots(), 1);
        let prevention = activity.sleep_prevention();
        assert!(
            matches!(prevention, SleepPrevention::Unavailable(_)),
            "{prevention:?}"
        );
        Ok(())
    }
}
