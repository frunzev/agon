use std::time::Duration;

use serde_json::{Value, json};

use crate::support::fake_engine::{EngineRunner, container_sandbox};
use crate::support::simulated_engine::EngineState;
use crate::support::waiting::wait_for;

const QUIET_PERIOD: Duration = Duration::from_secs(2);
const HEARTBEAT_LIMIT: Duration = Duration::from_secs(20);

fn start_container_runner(state: EngineState) -> EngineRunner {
    let Ok(started) = EngineRunner::start(&container_sandbox(), state) else {
        panic!("the container runner starts");
    };
    started
}

#[test]
fn a_missing_image_keeps_the_runner_from_claiming_and_says_why() {
    let started = start_container_runner(EngineState::NotSetUp);

    std::thread::sleep(QUIET_PERIOD);
    let status = started.read_status();
    let runners = started.list_runners();

    let expected = "The sandbox of the agents is not set up yet. Set up the \
         sandbox once, then agents can work in it.";
    assert_eq!(status["runner_problem"], json!(expected), "{status}");
    assert_eq!(status["runner_settings"]["sandbox"]["kind"], "container");
    assert_eq!(started.count_runner_requests(), 0);
    let Ok(runners) = runners else {
        panic!("the runners are listed");
    };
    assert_eq!(runners["this_device_problem"], json!(expected));
    assert_eq!(
        runners["this_device_settings"]["sandbox"]["kind"],
        "container"
    );
}

#[test]
fn a_broken_sandbox_keeps_the_runner_from_claiming_and_says_why() {
    let started = start_container_runner(EngineState::Broken);

    std::thread::sleep(QUIET_PERIOD);
    let status = started.read_status();

    let expected = "The sandbox of the agents does not work, so no agent \
         can work here: error: the engine refuses daemon";
    assert_eq!(status["runner_problem"], json!(expected), "{status}");
    assert_eq!(started.count_runner_requests(), 0);
}

#[test]
fn a_present_image_lets_the_runner_start() {
    let started = start_container_runner(EngineState::Ready);

    let announced = wait_for(HEARTBEAT_LIMIT, "a heartbeat", || {
        Ok((started.count_runner_requests() > 0).then_some(()))
    });
    let status = started.read_status();

    assert_eq!(announced, Ok(()));
    assert_eq!(status["runner_problem"], Value::Null, "{status}");
}
