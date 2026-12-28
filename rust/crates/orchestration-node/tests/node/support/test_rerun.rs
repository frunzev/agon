use std::env;
use std::process::Command;

use super::error_description::describe;

const RERUN_VARIABLE: &str = "NODE_TEST_RERUN";

pub fn is_rerun() -> bool {
    env::var_os(RERUN_VARIABLE).is_some()
}

pub fn rerun_alone(
    mut test_program: Command,
    test_name: &str,
) -> Result<String, String> {
    let rerun = test_program
        .args([test_name, "--exact", "--nocapture"])
        .env(RERUN_VARIABLE, test_name)
        .output()
        .map_err(describe)?;
    let logged_text = String::from_utf8_lossy(&rerun.stderr).into_owned();
    if !rerun.status.success() {
        return Err(logged_text);
    }
    Ok(logged_text)
}
