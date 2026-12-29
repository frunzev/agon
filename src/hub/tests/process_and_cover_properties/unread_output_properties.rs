use orchestration_core::terminal_screen::TerminalSize;
use orchestration_hub::interactive_terminal::{
    InteractiveTerminal, start_interactive_terminal,
};
use orchestration_hub::process_supervisor::{ProcessExit, start_process};
use proptest::prelude::*;

use crate::process_and_cover_properties::process_support::{
    CaseOutcome, finish_within_time_limit, read_next_line, shell_command,
};
use crate::process_and_cover_properties::target_folders::fail_with;

const WAITING_OUTPUT_LIMIT: usize = 64;
const PROCESS_CASES: u32 = 4;
const PRINT_TWICE_THEN_WAIT: &str =
    "echo \"$1\"; sleep 0.3; echo \"$1\"; sleep 60";
const EXIT_AFTER_AN_ANSWER: &str = "read answer; echo thanks; exit \"$1\"";
const ENTER_KEY: &str = "\r";
const TERMINAL_SIZE: TerminalSize = TerminalSize {
    columns: 80,
    rows: 24,
};

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROCESS_CASES))]

    #[test]
    fn test_forward_output_lines_property_closing_the_output_hangs_up(
        word in "[a-z]{1,8}",
    ) {
        finish_within_time_limit(move || -> CaseOutcome {
            let words = std::slice::from_ref(&word);
            let command = shell_command(PRINT_TWICE_THEN_WAIT, words);
            let mut process =
                start_process(&command).map_err(|problem| fail_with(&problem))?;
            prop_assert_eq!(&read_next_line(&mut process)?, &word);

            process.output_lines.close();
            let exit = process
                .wait_for_exit()
                .map_err(|problem| fail_with(&problem))?;

            let was_hung_up = matches!(exit, ProcessExit::KilledBySignal(_));
            prop_assert!(was_hung_up, "{exit:?}");
            Ok(())
        })?;
    }

    #[test]
    fn test_forward_output_text_property_typing_works_with_unread_output(
        code in 1_u32..256,
    ) {
        finish_within_time_limit(move || -> CaseOutcome {
            let codes = [code.to_string()];
            let command = shell_command(EXIT_AFTER_AN_ANSWER, &codes);
            let InteractiveTerminal {
                output,
                mut keyboard,
                stopper: _stopper,
                resizer: _resizer,
                mut process,
            } = start_interactive_terminal(
                &command,
                TERMINAL_SIZE,
                WAITING_OUTPUT_LIMIT,
            )
                .map_err(|problem| fail_with(&problem))?;
            drop(output);

            keyboard
                .send_keys(ENTER_KEY)
                .map_err(|problem| fail_with(&problem))?;
            let exit = process
                .wait_for_exit()
                .map_err(|problem| fail_with(&problem))?;

            prop_assert_eq!(exit, ProcessExit::FailedWithCode(code));
            Ok(())
        })?;
    }
}
