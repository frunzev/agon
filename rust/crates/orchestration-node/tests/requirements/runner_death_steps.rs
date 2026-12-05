use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::fleet_work::{
    CLAIM_LIMIT, ask_agent_to_change, find_step, release_agent, show_run,
    wait_for_step_running_on, wait_for_step_status,
};
use crate::runners_steps::captured;
use crate::runners_world::RunnersWorld;
use crate::unfinished_work_checks::{
    check_agent_started_with_change, wait_for_saved_unfinished_work,
};
use crate::waiting::wait_for;

const CHANGED_TEXT_PREFIX: &str = "work of the agent on ";
const FOLLOW_UP_PREFIX: &str = "Please go on with ";
const TIED_STEP_PATTERN: &str =
    "the step {string} of {string} is tied to the runner {string}";

fn plan_finished_step(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    world.pair_runner(&runner_name)?;
    let label = captured(captures, 1)?;
    let title = captured(captures, 2)?;
    world.plan_step(&title, &label, Some(&runner_name));
    Ok(())
}

fn wait_for_labeled_step_on(
    world: &mut RunnersWorld,
    runner_name: &str,
    label: &str,
    title: &str,
) -> Result<(), String> {
    let step = world.step_for_label(title, label)?;
    let run_id = world.task(title)?.run_id.clone();
    let device_id = world.device_id_of(runner_name)?;
    wait_for_step_running_on(world.fleet()?, &run_id, &step.name, &device_id)
}

fn runner_runs_step_of_task(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let label = captured(captures, 1)?;
    let title = captured(captures, 2)?;
    if world.is_observing() {
        return wait_for_labeled_step_on(world, &runner_name, &label, &title);
    }
    world.pair_runner(&runner_name)?;
    world.plan_step(&title, &label, None);
    world.start_task(&title)?;
    let step = world.step_for_label(&title, &label)?;
    world.make_runner_take(&runner_name, &title, &step.name)
}

fn runner_continues_step_of_task(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let label = captured(captures, 1)?;
    let title = captured(captures, 2)?;
    wait_for_labeled_step_on(world, &runner_name, &label, &title)
}

fn runner_continues_step(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let label = captured(captures, 1)?;
    let titles: Vec<String> = world.tasks.keys().cloned().collect();
    for title in titles {
        if world.step_for_label(&title, &label).is_ok() {
            return wait_for_labeled_step_on(
                world,
                &runner_name,
                &label,
                &title,
            );
        }
    }
    Err(format!("no task has the step {label}"))
}

fn runner_dies(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_observing();
    let runner_name = captured(captures, 0)?;
    world.fleet()?.runner_mut(&runner_name)?.kill();
    Ok(())
}

fn agent_changed_file(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let changed_path = captured(captures, 1)?;
    let title = captured(captures, 2)?;
    world.pair_runner(&runner_name)?;
    world.start_task(&title)?;
    let step = world.first_unfinished_step(&title)?;
    world.make_runner_take(&runner_name, &title, &step.name)?;

    let changed_text = format!("{CHANGED_TEXT_PREFIX}{runner_name}");
    let run_id = world.task(&title)?.run_id.clone();
    let fleet = world.fleet()?;
    ask_agent_to_change(fleet, &step.agent_key, &changed_path, &changed_text)?;
    let marker = fleet.records_folder().join(&step.agent_key).join("changed");
    wait_for(CLAIM_LIMIT, "the agent to change the file", || {
        Ok(marker.exists().then_some(()))
    })?;
    wait_for_saved_unfinished_work(fleet, &run_id, &step.name)?;
    world.changed_file = Some((changed_path, changed_text));
    Ok(())
}

fn agent_continues_task(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let title = captured(captures, 1)?;
    let device_id = world.device_id_of(&runner_name)?;
    let task = world.task(&title)?.clone();
    let fleet = world.fleet()?;
    let description = format!("{runner_name} to continue {title}");
    let step = wait_for(CLAIM_LIMIT, &description, || {
        let run = show_run(fleet, &task.run_id)?;
        let running = task.steps.iter().find(|step| {
            let shown = find_step(&run, &step.name);
            shown.is_some_and(|shown| {
                shown["status"] == "running" && shown["runner"] == device_id
            })
        });
        Ok(running.cloned())
    })?;
    world.continued_step = Some((runner_name, step));
    Ok(())
}

fn agent_starts_with_change(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let changed_path = captured(captures, 0)?;
    let (runner_name, step) = world
        .continued_step
        .clone()
        .ok_or("no agent continued the task")?;
    let (_path, changed_text) = world
        .changed_file
        .clone()
        .ok_or("no agent changed a file")?;
    let fleet = world.fleet()?;
    let runner_data = fleet.runner_data_folder(&runner_name)?;
    check_agent_started_with_change(
        fleet.records_folder(),
        &step.agent_key,
        &runner_data,
        (&changed_path, &changed_text),
    )
}

fn tie_step_to_runner(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let label = captured(captures, 0)?;
    let title = captured(captures, 1)?;
    let runner_name = captured(captures, 2)?;
    world.pair_runner(&runner_name)?;
    world.plan_step(&title, &label, None);
    world.start_task(&title)?;
    let step = world.step_for_label(&title, &label)?;
    world.make_runner_take(&runner_name, &title, &step.name)?;

    let run_id = world.task(&title)?.run_id.clone();
    let device_id = world.device_id_of(&runner_name)?;
    let workspace_id = world.fleet()?.workspace_id.clone();
    let fleet = world.fleet()?;
    release_agent(fleet, &step.agent_key)?;
    wait_for(CLAIM_LIMIT, "the run to finish", || {
        let run = show_run(fleet, &run_id)?;
        Ok((run["status"] == "done").then_some(()))
    })?;
    fleet
        .run(&json!({ "command": "pause_runner", "device_id": device_id }))?;
    fleet.run(&json!({
        "command": "send_chat_message",
        "workspace_id": workspace_id,
        "run_id": run_id,
        "text": format!("{FOLLOW_UP_PREFIX}{}", step.agent_key),
    }))?;
    wait_for_step_status(fleet, &run_id, &step.name, "waiting").map(|_run| ())
}

fn runner_comes_online_later(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_observing();
    let tasks: Vec<_> = world.tasks.values().cloned().collect();
    let fleet = world.fleet()?;
    let mut dead_runner_ids = Vec::new();
    for runner in fleet.runners.values() {
        if !runner.is_alive() {
            dead_runner_ids.push(runner.device_id.clone());
        }
    }
    for task in tasks {
        wait_for(CLAIM_LIMIT, "the dead runner's work to wait", || {
            let run = show_run(fleet, &task.run_id)?;
            let steps = run["steps"].as_array().cloned().unwrap_or_default();
            let is_held_by_dead = steps.iter().any(|step| {
                let is_unfinished = step["status"] != "done";
                let is_dead_holder =
                    dead_runner_ids.iter().any(|dead| step["runner"] == *dead);
                is_unfinished && is_dead_holder
            });
            Ok((!is_held_by_dead).then_some(()))
        })?;
    }
    world.pair_runner(&captured(captures, 0)?)
}

pub const DEATH_STEPS: &[StepDefinition<RunnersWorld>] = &[
    StepDefinition {
        pattern: "{string} finished the step {string} of the task {string}",
        handler: plan_finished_step,
    },
    StepDefinition {
        pattern: "{string} runs the step {string} of the task {string}",
        handler: runner_runs_step_of_task,
    },
    StepDefinition {
        pattern: "{string} continues the step {string} of the task {string}",
        handler: runner_continues_step_of_task,
    },
    StepDefinition {
        pattern: "{string} continues the step {string}",
        handler: runner_continues_step,
    },
    StepDefinition {
        pattern: "{string} dies",
        handler: runner_dies,
    },
    StepDefinition {
        pattern: "the agent on {string} changed {string} in {string}",
        handler: agent_changed_file,
    },
    StepDefinition {
        pattern: "the agent on {string} continues {string}",
        handler: agent_continues_task,
    },
    StepDefinition {
        pattern: "it starts with the change to {string}",
        handler: agent_starts_with_change,
    },
    StepDefinition {
        pattern: TIED_STEP_PATTERN,
        handler: tie_step_to_runner,
    },
    StepDefinition {
        pattern: "the runner {string} comes online later",
        handler: runner_comes_online_later,
    },
];
