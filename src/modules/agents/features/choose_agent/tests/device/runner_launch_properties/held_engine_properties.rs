use std::env;
use std::path::PathBuf;
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};
use tempfile::TempDir;

use crate::support::error_description::describe;
use crate::support::runner_bridge_properties::shell_desk::rerun_with_programs;
use crate::support::runner_host_properties::engine_scripts::{
    INFO_CALL, hold_call, read_calls, release_call,
};
use crate::support::runner_launch_properties::engine_desk::{
    READY_ENGINE, RUNNER_LIMIT, write_docker,
};
use crate::support::runner_launch_properties::launch_desk::{
    LaunchDesk, QUIET_PERIOD, count_runner_requests, local_settings,
    open_launch_desk, read_heartbeats, wait_for_first_heartbeat,
};
use crate::support::test_device::{DEFAULT_DEVICE_ROLE, read_device_id};
use crate::support::test_rerun::is_rerun;
use crate::support::waiting::wait_for;

const COMMANDS_TEST_NAME: &str = concat!(
    "choose_agent::device::runner_launch_properties::",
    "held_engine_properties::",
    "test_start_when_ready_property_a_held_engine_holds_one_command",
);
const CHOICE_TEST_NAME: &str = concat!(
    "choose_agent::device::runner_launch_properties::",
    "held_engine_properties::",
    "test_run_plan_property_only_the_latest_choice_runs",
);
const ROLE_TEST_NAME: &str = concat!(
    "choose_agent::device::runner_launch_properties::",
    "held_engine_properties::",
    "test_plan_runner_property_a_device_that_became_a_client_runs_nothing",
);
const BOTH_PLACES: [&str; 2] = ["local_process", "container"];
const LATEST_CHOICES: [[&str; 1]; 2] = [["container"], ["local_process"]];
const OTHER_COMMANDS: usize = 3;
const LAST_REQUEST_PAUSE: Duration = Duration::from_millis(500);

#[derive(Debug)]
struct HeldDesk {
    launch: LaunchDesk,
    engine_path: PathBuf,
}

impl HeldDesk {
    fn open() -> Result<Self, String> {
        let home = env::home_dir().ok_or("the test has no home folder")?;
        let engine_path = write_docker(&home, READY_ENGINE)?;
        let settings = local_settings(&[], 1);
        let launch = open_launch_desk(&settings, DEFAULT_DEVICE_ROLE)?;
        Ok(Self {
            launch,
            engine_path,
        })
    }

    fn choose_offers(&self, places: &[&str]) -> Result<Value, String> {
        self.launch.device.run(&json!({
            "command": "choose_agent_offers",
            "offers": places,
            "accepts_danger": true,
        }))
    }

    fn count_questions(&self) -> usize {
        let mut question_count = 0;
        for call in read_calls(&self.engine_path) {
            if call == INFO_CALL {
                question_count += 1;
            }
        }
        question_count
    }

    fn act_while_docker_hangs<Seen>(
        &self,
        act: impl FnOnce() -> Result<Seen, String>,
    ) -> Result<Seen, String> {
        let earlier_questions = self.count_questions();
        hold_call(&self.engine_path, INFO_CALL)?;
        thread::scope(|scope| {
            let asking = scope.spawn(|| self.choose_offers(&BOTH_PLACES));
            wait_for(RUNNER_LIMIT, "the question to Docker", || {
                let has_asked = self.count_questions() > earlier_questions;
                Ok(has_asked.then_some(()))
            })?;

            let seen = act()?;
            if asking.is_finished() {
                return Err("the others waited for Docker".to_owned());
            }

            release_call(&self.engine_path, INFO_CALL)?;
            let asked = asking.join();
            asked.map_err(|_| "the asking command panicked")??;
            Ok(seen)
        })
    }
}

fn rerun_in_a_new_home(test_name: &str) -> Result<(), String> {
    let home = TempDir::new().map_err(describe)?;
    rerun_with_programs(home.path(), test_name)?;
    Ok(())
}

#[test]
fn test_start_when_ready_property_a_held_engine_holds_one_command()
-> Result<(), String> {
    if !is_rerun() {
        return rerun_in_a_new_home(COMMANDS_TEST_NAME);
    }

    let held = HeldDesk::open()?;
    let question_count = held.act_while_docker_hangs(|| {
        for _ in 0..OTHER_COMMANDS {
            held.launch.device.run(&json!({ "command": "status" }))?;
        }
        Ok(held.count_questions())
    })?;

    assert_eq!(question_count, 1);
    Ok(())
}

#[test]
fn test_run_plan_property_only_the_latest_choice_runs() -> Result<(), String> {
    if !is_rerun() {
        return rerun_in_a_new_home(CHOICE_TEST_NAME);
    }

    let held = HeldDesk::open()?;
    let server = &held.launch.server;
    for latest_choice in LATEST_CHOICES {
        held.act_while_docker_hangs(|| held.choose_offers(&latest_choice))?;
        let expected_offers = json!(latest_choice);
        wait_for(RUNNER_LIMIT, "the latest choice", || {
            let last_heartbeat = read_heartbeats(server).pop();
            let last_offers =
                last_heartbeat.map(|heartbeat| heartbeat["offers"].clone());
            let runs_latest = last_offers.as_ref() == Some(&expected_offers);
            Ok(runs_latest.then_some(()))
        })?;
    }

    let earlier_choice = json!(BOTH_PLACES);
    for heartbeat in read_heartbeats(server) {
        assert_ne!(heartbeat["offers"], earlier_choice);
    }
    Ok(())
}

#[test]
fn test_plan_runner_property_a_device_that_became_a_client_runs_nothing()
-> Result<(), String> {
    if !is_rerun() {
        return rerun_in_a_new_home(ROLE_TEST_NAME);
    }

    let held = HeldDesk::open()?;
    let LaunchDesk { server, device } = &held.launch;
    wait_for_first_heartbeat(server)?;
    let becoming_a_client = json!({
        "command": "change_device_role",
        "device_id": read_device_id(device)?,
        "role": "client",
    });
    let request_count = held.act_while_docker_hangs(|| {
        device.run(&becoming_a_client)?;
        thread::sleep(LAST_REQUEST_PAUSE);
        Ok(count_runner_requests(server))
    })?;
    thread::sleep(QUIET_PERIOD);

    assert_eq!(count_runner_requests(server), request_count);
    Ok(())
}
