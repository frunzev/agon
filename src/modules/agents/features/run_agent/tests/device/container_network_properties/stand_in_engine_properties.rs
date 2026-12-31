use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use proptest::prelude::*;
use tempfile::TempDir;

const ENGINE_CASES: u32 = 4;
const ENGINE_SCRIPT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../modules/agents/tests/device/fixtures/container_engine/engine.sh"
);
const RUN_ARGUMENTS: [&str; 6] =
    ["run", "--name", "agent", "--network", "none", "--mount"];
const END_LIMIT: Duration = Duration::from_secs(5);
const CHECK_PAUSE: Duration = Duration::from_millis(50);

fn run_in_stand_in(
    script: &str,
    marker: &str,
    seconds: u32,
) -> Result<Option<i32>, TestCaseError> {
    let state = TempDir::new()?;
    let task = TempDir::new()?;
    let mount = format!(
        "type=bind,source={},target=/workspace",
        task.path().display()
    );
    let ending = Command::new("sh")
        .arg(ENGINE_SCRIPT)
        .args(RUN_ARGUMENTS)
        .args([&mount, "image", "sh", "-c", script, "sh", marker])
        .env("ENGINE_STATE", state.path())
        .env("CONTAINER_SECONDS", seconds.to_string())
        .status()?;
    Ok(ending.code())
}

fn is_marked_program_left(marker: &str) -> Result<bool, TestCaseError> {
    let deadline = Instant::now() + END_LIMIT;
    while Command::new("pgrep")
        .args(["-f", marker])
        .output()?
        .status
        .success()
    {
        if Instant::now() > deadline {
            return Ok(true);
        }
        thread::sleep(CHECK_PAUSE);
    }
    Ok(false)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(ENGINE_CASES))]

    #[test]
    fn test_start_isolated_property_nothing_outlives_the_time_limit(
        marker in "[a-z]{24}",
        seconds in 1_u32..3,
    ) {
        run_in_stand_in("sleep 60 & wait", &marker, seconds)?;

        prop_assert!(!is_marked_program_left(&marker)?);
    }

    #[test]
    fn test_start_isolated_property_the_exit_code_is_passed_on(
        marker in "[a-z]{24}",
        exit_code in 0_i32..256,
    ) {
        let script = format!("exit {exit_code}");

        let ending = run_in_stand_in(&script, &marker, 60)?;

        prop_assert_eq!(ending, Some(exit_code));
    }
}
