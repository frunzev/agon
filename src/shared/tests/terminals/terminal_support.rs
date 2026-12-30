use std::collections::BTreeMap;
use std::fmt::Display;
use std::thread;
use std::time::{Duration, Instant};

use agon_shared::content::TerminalSize;
use agon_shared::processes::{
    CommandSpecification, InteractiveTerminal, ProcessExit,
    start_interactive_terminal,
};
use proptest::prelude::*;

pub use crate::support::shell_support::shell_command;

const WAITING_OUTPUT_LIMIT: usize = 64;
pub const TERMINAL_CASES: u32 = 6;

const OUTPUT_LIMIT: Duration = Duration::from_secs(10);
const POLL_PAUSE: Duration = Duration::from_millis(10);
const TERMINAL_SIZE: TerminalSize = TerminalSize {
    columns: 200,
    rows: 30,
};

pub fn to_case_error(problem: impl Display) -> TestCaseError {
    TestCaseError::fail(problem.to_string())
}

pub fn start_script(
    script: &str,
    arguments: &[String],
) -> Result<InteractiveTerminal, TestCaseError> {
    let command = shell_command(script, arguments, BTreeMap::new(), None);
    start_interactive_terminal(&command, TERMINAL_SIZE, WAITING_OUTPUT_LIMIT)
        .map_err(|problem| TestCaseError::fail(problem.to_string()))
}

pub fn start_command(
    command: &CommandSpecification,
) -> Result<InteractiveTerminal, TestCaseError> {
    start_interactive_terminal(command, TERMINAL_SIZE, WAITING_OUTPUT_LIMIT)
        .map_err(|problem| TestCaseError::fail(problem.to_string()))
}

pub fn read_to_end(terminal: &mut InteractiveTerminal) -> String {
    let mut output = String::new();
    while let Some(text) = terminal.output.blocking_recv() {
        output.push_str(&text);
    }
    output
}

pub fn finish_program(
    terminal: &mut InteractiveTerminal,
) -> Result<(String, ProcessExit), TestCaseError> {
    let output = read_to_end(terminal);
    let exit = terminal
        .process
        .wait_for_exit()
        .map_err(|problem| TestCaseError::fail(problem.to_string()))?;
    Ok((output, exit))
}

pub fn read_until(
    terminal: &mut InteractiveTerminal,
    expected: &str,
) -> Result<String, TestCaseError> {
    let deadline = Instant::now() + OUTPUT_LIMIT;
    let mut output = String::new();
    while !output.contains(expected) {
        if Instant::now() >= deadline {
            let problem = format!("{expected:?} never came, got {output:?}");
            return Err(TestCaseError::fail(problem));
        }
        while let Ok(text) = terminal.output.try_recv() {
            output.push_str(&text);
        }
        thread::sleep(POLL_PAUSE);
    }
    Ok(output)
}
