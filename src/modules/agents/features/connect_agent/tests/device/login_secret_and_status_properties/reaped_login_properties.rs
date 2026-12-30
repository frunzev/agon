use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use nix::errno::Errno;
use nix::sys::wait::{WaitPidFlag, waitpid};
use nix::unistd::Pid;
use serde_json::{Value, json};
use tempfile::TempDir;

use super::login_records::{FAILED_STATE, STOPPED_PROBLEM, TERMINAL_PROBLEM};
use crate::support::error_description::describe;
use crate::support::program_outcome_properties::foreign_reaper::start_foreign_reaper;
use crate::support::runner_launch_properties::launch_desk::{
    local_settings, open_launch_desk,
};
use crate::support::test_device::{DEFAULT_DEVICE_ROLE, TestDevice};
use crate::support::test_rerun::{is_rerun, rerun_alone};
use crate::support::waiting::wait_for;

const TEST_NAME: &str = concat!(
    "connect_agent::device::login_secret_and_status_properties::",
    "reaped_login_properties::",
    "test_login_session_property_a_reaped_program_is_never_claimed_stopped",
);
const LONG_LOGIN_FIXTURES: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/long_login_bin");
const SYSTEM_SEARCH_PATH: &str = "/usr/bin:/bin";
const SEARCH_PATH_VARIABLE: &str = "PATH";
const RECORDS_VARIABLE: &str = "AGENT_RECORDS";
const ENDED_RECORD_NAME: &str = "login-ended";
const LOGIN_LIMIT: Duration = Duration::from_secs(120);
const RUNNING_STATE: &str = "running";
const REAPED_PROBLEM: &str = "No child processes";

#[derive(Debug)]
struct ReapedLogins {
    stopped: Result<Value, String>,
    ending: Value,
}

fn rerun_with_a_long_login() -> Result<String, String> {
    let records = TempDir::new().map_err(describe)?;
    let search_path = format!("{LONG_LOGIN_FIXTURES}:{SYSTEM_SEARCH_PATH}");
    let mut test_program = Command::new(env::current_exe().map_err(describe)?);
    test_program
        .env(SEARCH_PATH_VARIABLE, search_path)
        .env(RECORDS_VARIABLE, records.path());
    rerun_alone(test_program, TEST_NAME)
}

fn start_login(device: &TestDevice) -> Result<(), String> {
    device.run(&json!({
        "command": "start_agent_login",
        "agent": "claude_code",
        "place": "local_process",
    }))?;
    Ok(())
}

fn is_login_program_reaped(ended_record: &Path) -> Result<bool, String> {
    if !ended_record.exists() {
        return Ok(false);
    }
    let record = fs::read_to_string(ended_record).map_err(describe)?;
    let Ok(program_number) = record.trim().parse() else {
        return Ok(false);
    };
    let login_program = Pid::from_raw(program_number);
    let looked = waitpid(login_program, Some(WaitPidFlag::WNOHANG));
    Ok(looked == Err(Errno::ECHILD))
}

fn stop_after_the_program_is_reaped(
    device: &TestDevice,
) -> Result<Result<Value, String>, String> {
    let records = env::var_os(RECORDS_VARIABLE).ok_or("no records folder")?;
    let ended_record = PathBuf::from(records).join(ENDED_RECORD_NAME);
    start_login(device)?;
    wait_for(LOGIN_LIMIT, "the login program to be reaped", || {
        let is_reaped = is_login_program_reaped(&ended_record)?;
        Ok(is_reaped.then_some(()))
    })?;
    Ok(device.run(&json!({ "command": "stop_agent_login" })))
}

fn wait_for_login_end(device: &TestDevice) -> Result<Value, String> {
    start_login(device)?;
    wait_for(LOGIN_LIMIT, "the login to end", || {
        let login = device.run(&json!({ "command": "read_agent_login" }))?;
        Ok((login["state"] != RUNNING_STATE).then_some(login))
    })
}

fn log_in_beside_a_foreign_reaper() -> Result<ReapedLogins, String> {
    let settings = local_settings(&["mac".to_owned()], 1);
    let desk = open_launch_desk(&settings, DEFAULT_DEVICE_ROLE)?;
    let is_reaping = Arc::new(AtomicBool::new(true));
    let reaper = start_foreign_reaper(Arc::clone(&is_reaping));

    let stopped = stop_after_the_program_is_reaped(&desk.device);
    let ending = wait_for_login_end(&desk.device);

    is_reaping.store(false, Ordering::Relaxed);
    reaper.join().map_err(|_| "the reaper panicked")?;
    Ok(ReapedLogins {
        stopped: stopped?,
        ending: ending?,
    })
}

#[test]
fn test_login_session_property_a_reaped_program_is_never_claimed_stopped() {
    if !is_rerun() {
        let rerun = rerun_with_a_long_login();
        assert!(rerun.is_ok(), "{rerun:?}");
        return;
    }

    let logins = log_in_beside_a_foreign_reaper();

    let Ok(ReapedLogins { stopped, ending }) = logins else {
        panic!("the logins run: {logins:?}");
    };
    let refusal = stopped.err().unwrap_or_default();
    assert!(refusal.contains(TERMINAL_PROBLEM), "{refusal}");
    assert!(refusal.contains(REAPED_PROBLEM), "{refusal}");
    let problem = ending["problem"].as_str().unwrap_or_default();
    assert_eq!(ending["state"], FAILED_STATE);
    assert!(!problem.is_empty(), "{ending}");
    assert_ne!(problem, STOPPED_PROBLEM);
}
