use std::collections::BTreeMap;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::agent_runs::RETRY_COMMAND;
use crate::fleet::Fleet;
use crate::fleet_text::read_text;
use crate::fleet_work::{
    CLAIM_LIMIT, PlannedStep, show_run, wait_for_step_running_on,
};
use crate::fleet_workflows::{
    create_described_task, describe_task, start_created_task,
};
use crate::jobs_world::describe_one_agent;
use crate::runners_steps::{captured, captured_pair};
use crate::runners_world::{RunnersWorld, StartedTask};
use crate::waiting::wait_for;
use crate::workflow_agent_placing::specific_runner;

fn describe_task_only_on(
    fleet: &Fleet,
    title: &str,
    agent_key: &str,
    device_id: &str,
) -> Value {
    let doer = describe_one_agent();
    let mut task = describe_task(fleet, title, agent_key, &doer);
    task["runs_on"] = specific_runner(device_id);
    task
}

fn run_task_only_on(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let (title, runner_name) = captured_pair(captures)?;
    let device_id = world.device_id_of(&runner_name)?;
    let agent_key = world.plan_only_step().agent_key;

    let fleet = world.fleet()?;
    let task = describe_task_only_on(fleet, &title, &agent_key, &device_id);
    let task_id = create_described_task(fleet, &task)?;
    let run_id = start_created_task(fleet, &task_id)?;
    let name = read_text(&show_run(fleet, &run_id)?, "/steps/0/name")?;
    wait_for_step_running_on(fleet, &run_id, &name, &device_id)?;

    let started = StartedTask {
        run_id,
        steps: vec![PlannedStep { name, agent_key }],
        labels: BTreeMap::new(),
    };
    world.tasks.insert(title, started);
    Ok(())
}

fn remove_computer(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let device_id = world.device_id_of(&captured(captures, 0)?)?;
    let removal =
        json!({ "command": "revoke_device", "device_id": device_id });
    world.fleet()?.run(&removal).map(|_removed| ())
}

fn wait_for_named_failure(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let (title, runner_name) = captured_pair(captures)?;
    let run_id = world.run_id(&title)?;
    let fleet = world.fleet()?;
    let reason = wait_for(CLAIM_LIMIT, "the task to fail", || {
        let run = show_run(fleet, &run_id)?;
        Ok(run["failure"]["reason"].as_str().map(str::to_owned))
    })?;
    if !reason.contains(&runner_name) {
        return Err(format!("the reason names no {runner_name}: {reason}"));
    }
    Ok(())
}

fn choose_computer_and_retry(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let (runner_name, title) = captured_pair(captures)?;
    let run_id = world.run_id(&title)?;
    let agent_key = world.first_unfinished_step(&title)?.agent_key;
    let device_id = world.device_id_of(&runner_name)?;

    let fleet = world.fleet()?;
    let task_id = read_text(&show_run(fleet, &run_id)?, "/task_id")?;
    let changed_task =
        describe_task_only_on(fleet, &title, &agent_key, &device_id);
    fleet.run(&json!({
        "command": "update_task",
        "task_id": task_id,
        "task": changed_task,
    }))?;
    let retry = json!({ "command": RETRY_COMMAND, "run_id": run_id });
    fleet.run(&retry).map(|_retried| ())
}

pub const GONE_COMPUTER_STEPS: &[StepDefinition<RunnersWorld>] = &[
    StepDefinition {
        pattern: "the task {string} runs only on {string}",
        handler: run_task_only_on,
    },
    StepDefinition {
        pattern: "the user removes the computer {string}",
        handler: remove_computer,
    },
    StepDefinition {
        pattern: "the task {string} fails and names {string}",
        handler: wait_for_named_failure,
    },
    StepDefinition {
        pattern: "the user chooses {string} for {string} and retries it",
        handler: choose_computer_and_retry,
    },
];
