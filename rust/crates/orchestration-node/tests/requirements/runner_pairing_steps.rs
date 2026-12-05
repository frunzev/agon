use std::collections::BTreeSet;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::fleet_work::CLAIM_LIMIT;
use crate::runners_steps::captured;
use crate::runners_world::RunnersWorld;
use crate::waiting::wait_for;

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
        let runners = fleet.run(&json!({
            "command": "list_runners",
            "workspace_id": fleet.workspace_id,
        }))?;
        let listed =
            runners["runners"].as_array().cloned().unwrap_or_default();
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

pub const PAIRING_STEPS: &[StepDefinition<RunnersWorld>] = &[
    StepDefinition {
        pattern: "the runner {string} is paired",
        handler: pair_runner,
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
