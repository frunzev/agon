use orchestration_hub::interactive_terminal::InteractiveTerminal;
use proptest::prelude::*;

use crate::hub_files_and_terminal_properties::terminal_support::{
    TERMINAL_CASES, read_to_end, start_script,
};

const KEYBOARD_DEBUG: &str = "TerminalKeyboard { .. }";
const STOPPER_DEBUG: &str = "TerminalStopper { .. }";
const PROCESS_DEBUG: &str = "TerminalProcess { .. }";
const HIDDEN_FIELDS: [&str; 3] = ["writer", "killer", "child"];

type PrintTerminalPart = fn(&InteractiveTerminal) -> String;

fn start_finished_terminal(
    code: u8,
) -> Result<InteractiveTerminal, TestCaseError> {
    let mut terminal = start_script("exit \"$1\"", &[code.to_string()])?;
    let _output = read_to_end(&mut terminal);
    Ok(terminal)
}

fn shows_no_hidden_field(debug_text: &str) -> bool {
    HIDDEN_FIELDS
        .iter()
        .all(|field| !debug_text.contains(field))
}

fn expect_pretty_type_name(
    code: u8,
    type_name: &str,
    print_part: PrintTerminalPart,
) -> Result<(), TestCaseError> {
    let terminal = start_finished_terminal(code)?;

    let pretty = print_part(&terminal);

    prop_assert!(pretty.starts_with(type_name));
    prop_assert!(shows_no_hidden_field(&pretty), "{}", pretty);
    Ok(())
}

fn expect_same_text(
    first_code: u8,
    second_code: u8,
    print_part: PrintTerminalPart,
) -> Result<(), TestCaseError> {
    let first = start_finished_terminal(first_code)?;
    let second = start_finished_terminal(second_code)?;

    prop_assert_eq!(print_part(&first), print_part(&second));
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(TERMINAL_CASES))]

    #[test]
    fn test_terminal_keyboard_fmt_property_names_only_the_type(
        code in any::<u8>(),
    ) {
        let terminal = start_finished_terminal(code)?;

        prop_assert_eq!(format!("{:?}", terminal.keyboard), KEYBOARD_DEBUG);
    }

    #[test]
    fn test_terminal_keyboard_fmt_property_pretty_form_hides_the_writer(
        code in any::<u8>(),
    ) {
        expect_pretty_type_name(code, "TerminalKeyboard", |terminal| {
            format!("{:#?}", terminal.keyboard)
        })?;
    }

    #[test]
    fn test_terminal_keyboard_fmt_property_terminals_look_alike(
        first_code in any::<u8>(),
        second_code in any::<u8>(),
    ) {
        expect_same_text(first_code, second_code, |terminal| {
            format!("{:?}", terminal.keyboard)
        })?;
    }

    #[test]
    fn test_terminal_stopper_fmt_property_names_only_the_type(
        code in any::<u8>(),
    ) {
        let terminal = start_finished_terminal(code)?;

        prop_assert_eq!(format!("{:?}", terminal.stopper), STOPPER_DEBUG);
    }

    #[test]
    fn test_terminal_stopper_fmt_property_pretty_form_hides_the_killer(
        code in any::<u8>(),
    ) {
        expect_pretty_type_name(code, "TerminalStopper", |terminal| {
            format!("{:#?}", terminal.stopper)
        })?;
    }

    #[test]
    fn test_terminal_stopper_fmt_property_terminals_look_alike(
        first_code in any::<u8>(),
        second_code in any::<u8>(),
    ) {
        expect_same_text(first_code, second_code, |terminal| {
            format!("{:?}", terminal.stopper)
        })?;
    }

    #[test]
    fn test_terminal_process_fmt_property_names_only_the_type(
        code in any::<u8>(),
    ) {
        let terminal = start_finished_terminal(code)?;

        prop_assert_eq!(format!("{:?}", terminal.process), PROCESS_DEBUG);
    }

    #[test]
    fn test_terminal_process_fmt_property_pretty_form_hides_the_child(
        code in any::<u8>(),
    ) {
        expect_pretty_type_name(code, "TerminalProcess", |terminal| {
            format!("{:#?}", terminal.process)
        })?;
    }

    #[test]
    fn test_terminal_process_fmt_property_whole_terminal_shows_each_part(
        code in any::<u8>(),
    ) {
        let terminal = start_finished_terminal(code)?;

        let whole = format!("{terminal:?}");

        prop_assert!(whole.contains(KEYBOARD_DEBUG), "{}", whole);
        prop_assert!(whole.contains(STOPPER_DEBUG), "{}", whole);
        prop_assert!(whole.contains(PROCESS_DEBUG), "{}", whole);
    }
}
