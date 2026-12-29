use std::collections::BTreeMap;

use orchestration_core::terminal_screen::TerminalSize;
use orchestration_hub::command_specification::CommandSpecification;
use orchestration_hub::interactive_terminal::start_interactive_terminal;
use orchestration_hub::process_supervisor::{SupervisorError, start_process};
use proptest::prelude::*;

const WAITING_OUTPUT_LIMIT: usize = 64;
const MISSING_PROGRAM_FOLDER: &str = "/nonexistent";
const SEARCH_PATH_VARIABLE: &str = "PATH";
const SPAWN_CASES: u32 = 6;
const SMALL_SIZE: TerminalSize = TerminalSize {
    columns: 80,
    rows: 24,
};

fn missing_program_command(name: &str) -> CommandSpecification {
    CommandSpecification {
        program: format!("{MISSING_PROGRAM_FOLDER}/{name}"),
        arguments: Vec::new(),
        environment: BTreeMap::new(),
        working_directory: None,
    }
}

fn read_refused_program<Started: std::fmt::Debug>(
    started: Result<Started, SupervisorError>,
) -> Result<String, TestCaseError> {
    match started {
        Err(SupervisorError::StartProcess { program, .. }) => Ok(program),
        other => Err(TestCaseError::fail(format!("{other:?}"))),
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SPAWN_CASES))]

    #[test]
    fn test_spawn_terminal_command_property_names_the_unstartable_program(
        name in "[a-z]{4,12}",
    ) {
        let command = missing_program_command(&name);

        let piped = read_refused_program(start_process(&command))?;
        let interactive = read_refused_program(start_interactive_terminal(
            &command, SMALL_SIZE, WAITING_OUTPUT_LIMIT,
        ))?;

        prop_assert_eq!(&piped, &command.program);
        prop_assert_eq!(&interactive, &command.program);
    }

    #[test]
    fn test_spawn_terminal_command_property_a_missing_program_is_told_plainly(
        name in "[a-z]{4,12}",
        folders in prop::collection::vec("/nonexistent/[a-z]{1,8}", 1..4),
    ) {
        let command = CommandSpecification {
            program: name.clone(),
            environment: BTreeMap::from([(
                SEARCH_PATH_VARIABLE.to_owned(),
                folders.join(":"),
            )]),
            ..missing_program_command(&name)
        };

        let started = start_interactive_terminal(
            &command, SMALL_SIZE, WAITING_OUTPUT_LIMIT,
        );

        let told = started.map_err(|problem| problem.to_string()).err();
        let expected = format!(
            "could not start {name}: it is not installed on this computer"
        );
        prop_assert_eq!(told, Some(expected));
    }
}
