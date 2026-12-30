#[cfg(target_os = "macos")]
pub mod denied_power_control;

use std::env;
use std::error::Error;
use std::process::Command;

use super::test_rerun::has_run_the_test;

const RESTRICTED_VARIABLE: &str = "ORCHESTRATION_RESTRICTED_TEST";

pub fn is_restricted() -> bool {
    env::var_os(RESTRICTED_VARIABLE).is_some()
}

pub fn rerun_restricted(
    launcher: &str,
    launcher_arguments: &[&str],
    test_name: &str,
) -> Result<(), Box<dyn Error>> {
    let output = Command::new(launcher)
        .args(launcher_arguments)
        .arg(env::current_exe()?)
        .args([test_name, "--exact", "--nocapture"])
        .env(RESTRICTED_VARIABLE, test_name)
        .output()?;
    let report = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{report}");
    assert!(
        has_run_the_test(&output.stdout),
        "no test has the name {test_name}"
    );
    Ok(())
}
