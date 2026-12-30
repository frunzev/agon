use std::collections::BTreeSet;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::support::requirements::fleet_work::CLAIM_LIMIT;
use crate::support::requirements::listed_runners::{
    is_taking_new_runs, list_runners, wait_for_runner_online,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::runners_world::RunnersWorld;
use crate::support::waiting::wait_for;

const RUNNER_ROLE: &str = "runner";

fn pair_runner(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.pair_runner(&captured(captures, 0)?)
}

fn user_pairs_runner(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    table: &DataTable,
) -> Result<(), String> {
    world.start_observing();
    pair_runner(world, captures, table)
}

fn pair_two_runners(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.pair_runner(&captured(captures, 0)?)?;
    world.pair_runner(&captured(captures, 1)?)
}

fn pair_two_idle_runners(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    table: &DataTable,
) -> Result<(), String> {
    pair_two_runners(world, captures, table)?;
    let fleet = world.fleet()?;
    wait_for(CLAIM_LIMIT, "both runners to be online and idle", || {
        let listed = list_runners(fleet)?;
        let idle_count = listed
            .iter()
            .filter(|listed| {
                let runner = &listed["runner"];
                runner["online"] == true && runner["slots_busy"] == 0
            })
            .count();
        Ok((idle_count == 2).then_some(()))
    })
}

fn check_paired_runners(
    world: &mut RunnersWorld,
    _captures: &StepCaptures,
    table: &DataTable,
) -> Result<(), String> {
    let mut expected = BTreeSet::new();
    for row in table.iter().skip(1) {
        let name = row.first().ok_or("a table row has no runner")?;
        expected.insert(name.clone());
    }
    let devices = world.fleet()?.run(&json!({ "command": "list_devices" }))?;
    let mut paired = BTreeSet::new();
    for listed in devices.as_array().cloned().unwrap_or_default() {
        if listed["device"]["role"] == RUNNER_ROLE {
            let name = listed["device"]["name"].as_str().unwrap_or_default();
            paired.insert(name.to_owned());
        }
    }
    if paired != expected {
        return Err(format!("the paired runners are {paired:?}"));
    }
    Ok(())
}

fn switch_on_itself(
    world: &mut RunnersWorld,
    runner_name: &str,
    command_name: &str,
) -> Result<bool, String> {
    let fleet = world.fleet()?;
    let device_id = fleet.runner(runner_name)?.device_id.clone();
    wait_for_runner_online(fleet, &device_id)?;
    let switch = json!({ "command": command_name, "device_id": device_id });
    fleet.run_on_machine(runner_name, &switch)?;
    is_taking_new_runs(fleet, &device_id)
}

fn pause_on_itself(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_observing();
    let runner_name = captured(captures, 0)?;
    switch_on_itself(world, &runner_name, "pause_runner").map(|_taking| ())
}

fn resume_on_itself(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    if switch_on_itself(world, &runner_name, "resume_runner")? {
        return Ok(());
    }
    Err(format!("{runner_name} still takes no new runs"))
}

fn check_takes_no_new_runs(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let fleet = world.fleet()?;
    let device_id = fleet.runner(&runner_name)?.device_id.clone();
    if is_taking_new_runs(fleet, &device_id)? {
        return Err(format!("{runner_name} still takes new runs"));
    }
    Ok(())
}

pub const PAIRING_STEPS: &[StepDefinition<RunnersWorld>] = &[
    StepDefinition {
        pattern: "the runner {string} is paired",
        handler: pair_runner,
    },
    StepDefinition {
        pattern: "the user presses \"Pause new runs\" on {string} itself",
        handler: pause_on_itself,
    },
    StepDefinition {
        pattern: "{string} takes no new runs",
        handler: check_takes_no_new_runs,
    },
    StepDefinition {
        pattern: "the user can press \"Resume new runs\" on {string} itself",
        handler: resume_on_itself,
    },
    StepDefinition {
        pattern: "only the runner {string} is paired",
        handler: pair_runner,
    },
    StepDefinition {
        pattern: "the user pairs the runner {string}",
        handler: user_pairs_runner,
    },
    StepDefinition {
        pattern: "the paired runners are:",
        handler: check_paired_runners,
    },
    StepDefinition {
        pattern: "the runners {string} and {string} are paired",
        handler: pair_two_runners,
    },
    StepDefinition {
        pattern: "the runners {string} and {string} are paired and idle",
        handler: pair_two_idle_runners,
    },
];
