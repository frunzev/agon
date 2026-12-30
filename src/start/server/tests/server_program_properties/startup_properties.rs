use std::error::Error;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

use proptest::prelude::*;
use tempfile::TempDir;

use crate::started_program::{
    SAVED_CODE_LINE_START, SETUP_CODE_FILE_NAME, server_program_on,
};

const PROGRAM_CASES: u32 = 2;
const LISTENING_LINE_START: &str = "orchestration server listening on ";

const LISTEN_ADDRESS_PATTERN: &str = "(127\\.0\\.0\\.1|localhost):0";
const STOP_LIMIT: Duration = Duration::from_secs(5);

struct StartedProgram {
    program: Child,
    shown_lines: Vec<String>,
}

fn start_program(
    listen_address: &str,
    data_directory: &Path,
) -> Result<StartedProgram, Box<dyn Error>> {
    let mut program =
        server_program_on(listen_address, data_directory).spawn()?;
    let shown_stream = program.stderr.take().ok_or("no piped stream")?;
    let shown_lines = BufReader::new(shown_stream)
        .lines()
        .take(2)
        .collect::<Result<_, _>>()?;
    Ok(StartedProgram {
        program,
        shown_lines,
    })
}

fn any_stop_signal() -> impl Strategy<Value = &'static str> {
    prop_oneof![Just("-INT"), Just("-TERM")]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROGRAM_CASES))]

    #[test]
    fn test_serve_property_a_free_port_is_announced_and_kept_open(
        listen_address in LISTEN_ADDRESS_PATTERN,
    ) {
        let directory = TempDir::new()?;

        let StartedProgram { mut program, shown_lines } =
            start_program(&listen_address, directory.path())
                .map_err(|problem| TestCaseError::fail(problem.to_string()))?;
        let ended = program.try_wait()?;
        program.kill()?;
        program.wait()?;

        prop_assert!(shown_lines[0].starts_with(SAVED_CODE_LINE_START));
        let expected_line = format!("{LISTENING_LINE_START}{listen_address}");
        prop_assert_eq!(&shown_lines[1], &expected_line);
        prop_assert!(ended.is_none());
    }

    #[test]
    fn test_serve_property_a_captured_log_names_only_the_setup_code_file(
        listen_address in LISTEN_ADDRESS_PATTERN,
    ) {
        let directory = TempDir::new()?;
        let StartedProgram { mut program, shown_lines } =
            start_program(&listen_address, directory.path())
                .map_err(|problem| TestCaseError::fail(problem.to_string()))?;
        program.kill()?;
        program.wait()?;

        let code_path = directory.path().join(SETUP_CODE_FILE_NAME);
        let saved_code = fs::read_to_string(&code_path)?;
        let shown_path = code_path.display().to_string();
        let captured_log = shown_lines.join("\n");
        prop_assert!(!captured_log.contains(&saved_code), "{captured_log}");
        prop_assert!(captured_log.contains(&shown_path), "{captured_log}");
    }

    #[test]
    fn test_serve_property_a_stop_signal_ends_the_program_cleanly(
        stop_signal in any_stop_signal(),
        listen_address in LISTEN_ADDRESS_PATTERN,
    ) {
        let directory = TempDir::new()?;
        let StartedProgram { mut program, .. } =
            start_program(&listen_address, directory.path())
                .map_err(|problem| TestCaseError::fail(problem.to_string()))?;
        let asked_at = Instant::now();

        let asked = Command::new("kill")
            .args([stop_signal, &program.id().to_string()])
            .status()?;
        let ending = program.wait()?;

        prop_assert!(asked.success());
        prop_assert!(ending.success(), "{ending:?}");
        prop_assert!(asked_at.elapsed() < STOP_LIMIT);
    }
}
