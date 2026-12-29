use std::time::Duration;

use orchestration_core::terminal_screen::TerminalSize;
use orchestration_hub::command_specification::CommandSpecification;
use orchestration_hub::interactive_terminal::{
    InteractiveTerminal, start_interactive_terminal,
};
use orchestration_hub::local_process_guard::guard_local_process;
use orchestration_hub::program_questions::ask_program;
use proptest::prelude::*;
use proptest::sample::select;

use super::guarded_folders::{command_of, prepare_folders, to_case_error};

const OUTSIDE_CASES: u32 = 6;
const ANSWER_LIMIT: Duration = Duration::from_secs(20);
const SHELL: &str = "/bin/sh";
const SCRIPT_OPTION: &str = "-c";
const OUTSIDE_SCRIPT: &str = "echo $$ $(tty); exec cat";
const LINE_END: &str = "\r\n";
const ENDING_SIGNALS: [&str; 4] = ["TERM", "KILL", "HUP", "USR1"];
const TERMINAL_OPENINGS: [&str; 3] = ["<", ">", "<>"];
const WAITING_OUTPUT_LIMIT: usize = 64;
const TERMINAL_SIZE: TerminalSize = TerminalSize {
    columns: 80,
    rows: 24,
};

#[derive(Debug)]
struct OutsideProgram {
    terminal: InteractiveTerminal,
    process_id: String,
    terminal_name: String,
}

impl OutsideProgram {
    fn start() -> Result<Self, TestCaseError> {
        let mut terminal = start_interactive_terminal(
            &describe_script(OUTSIDE_SCRIPT),
            TERMINAL_SIZE,
            WAITING_OUTPUT_LIMIT,
        )?;
        let introduction = read_until(&mut terminal, LINE_END)?;
        let (process_id, terminal_name) = introduction
            .trim_end()
            .split_once(' ')
            .ok_or_else(|| to_case_error("the program has no terminal"))?;
        Ok(Self {
            terminal,
            process_id: process_id.to_owned(),
            terminal_name: terminal_name.to_owned(),
        })
    }

    fn check_answer(mut self, typed_line: &str) -> Result<(), TestCaseError> {
        self.terminal
            .keyboard
            .send_keys(&format!("{typed_line}\r"))?;
        let echo_and_answer =
            format!("{typed_line}{LINE_END}{typed_line}{LINE_END}");
        let shown_text = read_until(&mut self.terminal, &echo_and_answer)?;
        self.terminal.stopper.stop()?;
        prop_assert_eq!(shown_text, echo_and_answer);
        Ok(())
    }
}

fn read_until(
    terminal: &mut InteractiveTerminal,
    ending: &str,
) -> Result<String, TestCaseError> {
    let mut shown_text = String::new();
    while !shown_text.ends_with(ending) {
        let text = terminal.output.blocking_recv();
        let text = text.ok_or_else(|| to_case_error("the program ended"))?;
        shown_text.push_str(&text);
    }
    Ok(shown_text)
}

fn describe_script(script: &str) -> CommandSpecification {
    command_of(SHELL, &[SCRIPT_OPTION.to_owned(), script.to_owned()])
}

fn describe_terminal_script(script: &str) -> String {
    if cfg!(target_os = "macos") {
        return format!("script -q /dev/null sh -c '{script}'");
    }
    format!("script -q -e -c '{script}' /dev/null")
}

fn succeeds_under_the_guard(script: &str) -> Result<bool, TestCaseError> {
    let folders = prepare_folders("home", 0)?;
    let command = describe_script(script);
    let guarded =
        guard_local_process(&command, &folders.mounts, &folders.guard)?;
    let answer = ask_program(&guarded, ANSWER_LIMIT)?;
    let answer = answer.ok_or_else(|| to_case_error("the program hangs"))?;
    Ok(answer.has_succeeded)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(OUTSIDE_CASES))]

    #[test]
    fn test_guard_local_process_property_outside_programs_are_not_ended(
        signal in select(ENDING_SIGNALS.to_vec()),
        typed_line in "[a-z]{8}",
    ) {
        let outside = OutsideProgram::start()?;
        let process_id = &outside.process_id;
        let ending_script = format!("kill -{signal} {process_id}");
        let asking_script = format!("kill -0 {process_id}");

        prop_assert!(!succeeds_under_the_guard(&ending_script)?);
        let sees_other_programs = succeeds_under_the_guard(&asking_script)?;
        prop_assert_eq!(sees_other_programs, cfg!(target_os = "macos"));
        outside.check_answer(&typed_line)?;
    }

    #[test]
    fn test_guard_local_process_property_outside_terminals_stay_closed(
        opening in select(TERMINAL_OPENINGS.to_vec()),
        typed_line in "[a-z]{8}",
    ) {
        let outside = OutsideProgram::start()?;
        let opening_script = format!(": {opening} {}", outside.terminal_name);

        prop_assert!(!succeeds_under_the_guard(&opening_script)?);
        outside.check_answer(&typed_line)?;
    }

    #[test]
    fn test_guard_local_process_property_own_programs_and_terminals_work(
        signal in select(ENDING_SIGNALS.to_vec()),
        opening in select(TERMINAL_OPENINGS.to_vec()),
    ) {
        let ending_script = format!("sleep 60 & kill -{signal} $!");
        let opening_script =
            describe_terminal_script(&format!(": {opening} $(tty)"));

        prop_assert!(succeeds_under_the_guard(&ending_script)?);
        prop_assert!(succeeds_under_the_guard(&opening_script)?);
    }
}
