use std::thread;
use std::time::Duration;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::terminal_shells::choose_terminals;
use crate::support::requirements::terminal_world::{
    TerminalWorld, describe_opening,
};

const SEVERAL_TRUST_CHECKS: Duration = Duration::from_secs(16);

pub fn allow_other_devices(
    world: &mut TerminalWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    for runner_name in &captures.texts {
        world.choose_terminal_access(runner_name, true)?;
    }
    Ok(())
}

pub fn stop_allowing_other_devices(
    world: &mut TerminalWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.choose_terminal_access(&captured(captures, 0)?, false)
}

pub fn ask_for_named_terminal(
    world: &mut TerminalWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let fleet = world.fleet()?;
    let runner_id = fleet.runner(&runner_name)?.device_id.clone();
    let outcome = fleet.run(&describe_opening(&runner_id));
    world.request_outcome = Some(outcome);
    Ok(())
}

pub fn revoke_and_wait(
    world: &mut TerminalWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let fleet = world.fleet()?;
    let device_id = fleet.runner(&captured(captures, 0)?)?.device_id.clone();
    fleet.run(&json!({
        "command": "revoke_device",
        "device_id": device_id,
    }))?;
    thread::sleep(SEVERAL_TRUST_CHECKS);
    Ok(())
}

impl TerminalWorld {
    pub fn choose_terminal_access(
        &mut self,
        runner_name: &str,
        allowed: bool,
    ) -> Result<(), String> {
        choose_terminals(self.fleet()?, runner_name, allowed)
    }
}
