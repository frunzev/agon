use std::thread;
use std::time::Duration;

use orchestration_hub::piped_process::{PipedProcess, start_piped_process};
use orchestration_hub::process_supervisor::{ProcessExit, SupervisorError};
use proptest::collection::vec;
use proptest::prelude::*;

use crate::process_and_cover_properties::command_run_checks::{
    any_variables, expect_every_variable, expect_run_in_working_folder,
    expect_unchanged_arguments, print_folder_command,
};
use crate::process_and_cover_properties::process_support::{
    CaseOutcome, any_printed_word, finish_within_time_limit, read_every_line,
    run_piped_to_end, shell_command, start_piped,
};
use crate::process_and_cover_properties::target_folders::{
    create_target_folder, fail_with,
};

const PROCESS_CASES: u32 = 6;
const COPY_INPUT: &str = "/bin/cat";
const EXIT_SETTLING_TIME: Duration = Duration::from_millis(300);

fn any_input_line() -> impl Strategy<Value = String> {
    "[a-zA-Z0-9é中😀 {}\":,._\\t-]{0,40}"
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROCESS_CASES))]

    #[test]
    fn test_start_piped_process_property_refuses_a_missing_folder(
        missing_name in "[a-z0-9]{1,12}",
    ) {
        finish_within_time_limit(move || -> CaseOutcome {
            let root = create_target_folder()?;
            let missing = root.path().join(missing_name);
            let command = print_folder_command(&missing);

            let started = start_piped_process(&command);

            let is_refused =
                matches!(started, Err(SupervisorError::StartProcess { .. }));
            prop_assert!(is_refused);
            Ok(())
        })?;
    }

    #[test]
    fn test_start_piped_process_property_merges_both_output_streams(
        printed in vec("[a-z0-9 ]{0,12}", 0..4),
        complained in vec("[A-Z0-9 ]{0,12}", 0..4),
    ) {
        finish_within_time_limit(move || -> CaseOutcome {
            let mut arguments = vec![printed.len().to_string()];
            arguments.extend(printed.iter().cloned());
            arguments.extend(complained.iter().cloned());
            let script = "count=$1; shift; i=0; for word in \"$@\"; do \
                if [ $i -lt $count ]; then printf '%s\\n' \"$word\"; \
                else printf '%s\\n' \"$word\" >&2; fi; i=$((i+1)); done";

            let (mut lines, _exit) =
                run_piped_to_end(&shell_command(script, &arguments))?;

            let mut expected = printed;
            expected.extend(complained);
            lines.sort();
            expected.sort();
            prop_assert_eq!(lines, expected);
            Ok(())
        })?;
    }

    #[test]
    fn test_build_piped_command_property_passes_arguments_unchanged(
        arguments in vec(any_printed_word(), 0..6),
    ) {
        finish_within_time_limit(move || -> CaseOutcome {
            expect_unchanged_arguments(run_piped_to_end, &arguments)
        })?;
    }

    #[test]
    fn test_build_piped_command_property_sets_every_variable(
        variables in any_variables(),
    ) {
        finish_within_time_limit(move || -> CaseOutcome {
            expect_every_variable(run_piped_to_end, &variables)
        })?;
    }

    #[test]
    fn test_build_piped_command_property_runs_in_its_working_directory(
        folder_name in "[a-zA-Z0-9é中 _-]{1,16}",
    ) {
        finish_within_time_limit(move || -> CaseOutcome {
            expect_run_in_working_folder(run_piped_to_end, &folder_name)
        })?;
    }

    #[test]
    fn test_forward_input_lines_property_every_line_arrives_unchanged(
        written_lines in vec(any_input_line(), 0..8),
    ) {
        finish_within_time_limit(move || -> CaseOutcome {
            let mut command = shell_command("", &[]);
            command.program = COPY_INPUT.to_owned();
            command.arguments = Vec::new();
            let PipedProcess { mut process, input_lines } =
                start_piped(&command)?;

            for line in &written_lines {
                input_lines
                    .send(line.clone())
                    .map_err(|problem| fail_with(&problem))?;
            }
            drop(input_lines);
            let lines = read_every_line(&mut process);
            let exit = process
                .wait_for_exit()
                .map_err(|problem| fail_with(&problem))?;

            prop_assert_eq!(lines, written_lines);
            prop_assert_eq!(exit, ProcessExit::Succeeded);
            Ok(())
        })?;
    }

    #[test]
    fn test_forward_input_lines_property_closing_input_ends_the_reader(
        line_count in 0_usize..4,
    ) {
        finish_within_time_limit(move || -> CaseOutcome {
            let script = "count=0; while IFS= read -r line; do \
                count=$((count+1)); done; echo \"$count\"";
            let PipedProcess { mut process, input_lines } =
                start_piped(&shell_command(script, &[]))?;

            for _ in 0..line_count {
                input_lines
                    .send(String::new())
                    .map_err(|problem| fail_with(&problem))?;
            }
            drop(input_lines);
            let lines = read_every_line(&mut process);

            prop_assert_eq!(lines, vec![line_count.to_string()]);
            Ok(())
        })?;
    }

    #[test]
    fn test_forward_input_lines_property_writing_after_the_end_is_harmless(
        late_lines in vec(any_input_line(), 1..6),
    ) {
        finish_within_time_limit(move || -> CaseOutcome {
            let PipedProcess { mut process, input_lines } =
                start_piped(&shell_command("exit 0", &[]))?;
            read_every_line(&mut process);
            thread::sleep(EXIT_SETTLING_TIME);

            for line in late_lines {
                let _sending_may_fail_once_input_closed =
                    input_lines.send(line);
            }
            let exit = process
                .wait_for_exit()
                .map_err(|problem| fail_with(&problem))?;

            prop_assert_eq!(exit, ProcessExit::Succeeded);
            Ok(())
        })?;
    }

}
