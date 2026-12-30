use std::thread::sleep;
use std::time::Duration;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::support::requirements::fleet_machines::PendingJoin;
use crate::support::requirements::link_world::LinkWorld;
use crate::support::requirements::listed_runners::{
    is_runner_online, wait_for_runner_online,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::watched_runs::find_device_id;

const JOINING_ROLE: &str = "runner";
const APPROVED_STATE: &str = "approved";
const REPORTING_TIME: Duration = Duration::from_secs(5);

fn approve_without_the_user(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let fleet = world.fleet()?;
    let pending =
        fleet.start_joining_unconfirmed(&machine_name, JOINING_ROLE)?;
    let workspace_id = fleet.workspace_id.clone();
    fleet.approve_session(&pending.session, &workspace_id)?;
    world.trust.pending_join = Some(pending);
    Ok(())
}

fn take_pending_join(world: &mut LinkWorld) -> Result<PendingJoin, String> {
    let pending = world.trust.pending_join.take();
    pending.ok_or_else(|| "no machine is joining".to_owned())
}

fn leave_unconfirmed(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let mut pending = take_pending_join(world)?;
    let machine_name = captured(captures, 0)?;
    if pending.read_join_state()? == APPROVED_STATE {
        return Err(format!("{machine_name} joined without the user"));
    }
    sleep(REPORTING_TIME);
    world.trust.pending_join = Some(pending);
    Ok(())
}

fn check_nothing_reported(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let mut pending = take_pending_join(world)?;
    let status = pending.process.run(&json!({ "command": "status" }))?;
    let fleet = world.fleet()?;
    let device_id = find_device_id(fleet, &machine_name)?;
    if status["account"] != Value::Null || is_runner_online(fleet, &device_id)?
    {
        return Err(format!("{machine_name} trusts the server: {status}"));
    }

    pending.confirm_words()?;
    pending.read_join_state()?;
    wait_for_runner_online(fleet, &device_id)
}

pub const FALSE_SERVER_STEPS: &[StepDefinition<LinkWorld>] = &[
    StepDefinition {
        pattern: "a false app server tells {string} that it is approved",
        handler: approve_without_the_user,
    },
    StepDefinition {
        pattern: "the user has not confirmed the words on {string}",
        handler: leave_unconfirmed,
    },
    StepDefinition {
        pattern: "{string} sends that server none of its data",
        handler: check_nothing_reported,
    },
];
