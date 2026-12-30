use serde_json::{Value, json};

use crate::support::requirements::agent_starts::{
    AgentStart, wait_for_start_under,
};
use crate::support::requirements::fleet_work::{
    show_run, wait_for_step_running_on,
};
use crate::support::requirements::workflows_world::WorkflowsWorld;

pub fn specific_runner(device_id: &str) -> Value {
    json!({ "kind": "specific_runner", "device_id": device_id })
}

pub fn pair_and_target(
    world: &mut WorkflowsWorld,
    runner_name: &str,
) -> Result<Value, String> {
    let fleet = world.fleet()?;
    fleet.pair_runner(runner_name)?;
    let device_id = fleet.runner(runner_name)?.device_id.clone();
    Ok(specific_runner(&device_id))
}

pub fn wait_for_agent_on_runner(
    world: &mut WorkflowsWorld,
    agent_label: &str,
    runner_name: &str,
) -> Result<AgentStart, String> {
    let started = world.find_started_agent(agent_label)?;
    let fleet = world.fleet()?;
    let device_id = fleet.runner(runner_name)?.device_id.clone();
    let step_name = &started.agent.name;
    let waiting = wait_for_step_running_on(
        fleet,
        &started.run_id,
        step_name,
        &device_id,
    );
    if let Err(problem) = waiting {
        let run = show_run(fleet, &started.run_id)?;
        return Err(format!("{problem}; the run is {run}"));
    }
    let runner_data = fleet.runner_data_folder(runner_name)?;
    let records = fleet.records_folder();
    wait_for_start_under(records, &started.agent.agent_key, &runner_data)
}
