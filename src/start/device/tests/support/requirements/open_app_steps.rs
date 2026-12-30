use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::thread;
use std::time::Duration;

use agon_modules::tasks::RUNNERS;
use agon_shared::encryption::DeviceIdentity;
use chrono::Utc;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::requirements::listed_runners::wait_for_runner_online;
use crate::support::requirements::machine_identities::read_device_identity;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::runners_world::RunnersWorld;
use crate::support::requirements::signed_calls::{
    READING_METHOD, send_call, sign_call,
};

const CALL_PAUSE: Duration = Duration::from_secs(1);

fn call_as_the_app(
    server_address: &str,
    identity: &DeviceIdentity,
) -> Result<(), String> {
    let call = sign_call(identity, READING_METHOD, RUNNERS, Utc::now())?;
    let answer = send_call(server_address, &call)?;
    if answer.is_refused() {
        return Err(format!("the app was refused: {}", answer.message));
    }
    Ok(())
}

fn keep_app_open(
    server_address: String,
    identity: DeviceIdentity,
) -> Sender<()> {
    let (open_app, closing) = channel();
    thread::spawn(move || {
        while closing.recv_timeout(CALL_PAUSE)
            == Err(RecvTimeoutError::Timeout)
        {
            let _call_outcome = call_as_the_app(&server_address, &identity);
        }
    });
    open_app
}

fn stop_only_the_runner(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_observing();
    let runner_name = captured(captures, 0)?;
    let device_id = world.device_id_of(&runner_name)?;
    let fleet = world.fleet()?;
    wait_for_runner_online(fleet, &device_id)?;

    let data_folder = fleet.runner_data_folder(&runner_name)?;
    let identity = read_device_identity(&data_folder)?;
    let server_address = fleet.server.address.clone();
    call_as_the_app(&server_address, &identity)?;
    fleet.runner_mut(&runner_name)?.kill();
    world.open_app = Some(keep_app_open(server_address, identity));
    Ok(())
}

pub const OPEN_APP_STEPS: &[StepDefinition<RunnersWorld>] =
    &[StepDefinition {
        pattern: "the runner on {string} stops while its app stays open",
        handler: stop_only_the_runner,
    }];
