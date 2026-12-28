use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use orchestration_hub::command_specification::CommandSpecification;
use orchestration_hub::process_supervisor::ProcessExit;
use orchestration_runner::ended_process::{run_to_its_end, run_with_input};
use proptest::collection::vec;
use proptest::prelude::*;
use tokio::runtime::Runtime;
use tokio::time::timeout;

use crate::shell_support::shell_command;

const ENDING_CASES: u32 = 3;
const NO_SHRINKING: u32 = 0;
const MOST_LINES: u32 = 20_000;
const HIGHEST_CODE: u32 = 255;
const PATIENCE: Duration = Duration::from_secs(10);
const LINE_SEPARATOR: &str = "\n";
const REPEATING_PROGRAM: &str = "cat";
const COUNTING_PROGRAM: &str = r#"
line=0
while [ "$line" -lt "$1" ]; do
    line=$((line + 1))
    echo "$line"
done
while [ -d "$3" ]; do sleep 0.1; done &
exit "$2"
"#;

fn describe_counting_program(
    line_count: u32,
    code: u32,
    left_program_runs_while: &Path,
) -> CommandSpecification {
    let arguments = [
        line_count.to_string(),
        code.to_string(),
        left_program_runs_while.display().to_string(),
    ];
    shell_command(COUNTING_PROGRAM, &arguments, BTreeMap::new(), None)
}

fn count_up_to(line_count: u32) -> String {
    let mut lines = Vec::new();
    for number in 1..=line_count {
        lines.push(number.to_string());
    }
    lines.join(LINE_SEPARATOR)
}

fn describe_exit(code: u32) -> ProcessExit {
    if code == 0 {
        return ProcessExit::Succeeded;
    }
    ProcessExit::FailedWithCode(code)
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: ENDING_CASES,
        max_shrink_iters: NO_SHRINKING,
        ..ProptestConfig::default()
    })]

    #[test]
    fn test_run_to_its_end_property_a_program_left_running_holds_nothing_up(
        line_count in prop_oneof![Just(0_u32), 1..=MOST_LINES],
        code in prop_oneof![Just(0_u32), 1..=HIGHEST_CODE],
    ) {
        let folder = tempfile::tempdir()?;
        let command =
            describe_counting_program(line_count, code, folder.path());

        let ended = Runtime::new()?.block_on(async {
            timeout(PATIENCE, run_to_its_end(&command)).await
        })??;

        prop_assert_eq!(ended.exit, describe_exit(code));
        let is_whole = ended.output == count_up_to(line_count);
        prop_assert!(is_whole, "only {} bytes arrived", ended.output.len());
    }

    #[test]
    fn test_run_with_input_property_the_program_reads_every_line(
        lines in vec("[a-z ]{0,20}", 0..5),
    ) {
        let command =
            shell_command(REPEATING_PROGRAM, &[], BTreeMap::new(), None);

        let ended = Runtime::new()?.block_on(async {
            timeout(PATIENCE, run_with_input(&command, &lines)).await
        })??;

        prop_assert_eq!(ended.exit, ProcessExit::Succeeded);
        prop_assert_eq!(ended.output, lines.join(LINE_SEPARATOR));
    }
}
