use std::collections::BTreeSet;
use std::thread;
use std::time::{Duration, Instant};

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::requirements::fleet_work::{
    CLAIM_LIMIT, find_step, is_step_running_on, show_run,
};
use crate::support::requirements::runners_steps::{captured, captured_pair};
use crate::support::requirements::runners_world::RunnersWorld;

const RUNNING_CHECK_PAUSE: Duration = Duration::from_millis(200);

fn start_two_tasks(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_observing();
    world.start_task(&captured(captures, 0)?)?;
    world.start_task(&captured(captures, 1)?)
}

fn start_one_task(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_observing();
    world.start_task(&captured(captures, 0)?)
}

fn read_running_holders(
    world: &mut RunnersWorld,
) -> Result<Vec<String>, String> {
    let tasks: Vec<_> = world.tasks.values().cloned().collect();
    let fleet = world.fleet()?;
    let mut holders = Vec::new();
    for task in tasks {
        let run = show_run(fleet, &task.run_id)?;
        for step in &task.steps {
            let shown = find_step(&run, &step.name);
            if let Some(shown) =
                shown.filter(|shown| shown["status"] == "running")
            {
                holders.push(
                    shown["runner"].as_str().unwrap_or_default().to_owned(),
                );
            }
        }
    }
    Ok(holders)
}

fn check_both_running(
    world: &mut RunnersWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let deadline = Instant::now() + CLAIM_LIMIT;
    loop {
        let holders = read_running_holders(world)?;
        if holders.len() == 2 {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(format!("the running steps are held by {holders:?}"));
        }
        thread::sleep(RUNNING_CHECK_PAUSE);
    }
}

fn check_one_task_each(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let first = world.device_id_of(&captured(captures, 0)?)?;
    let second = world.device_id_of(&captured(captures, 1)?)?;
    let holders: BTreeSet<String> =
        read_running_holders(world)?.into_iter().collect();
    let expected: BTreeSet<String> = [first, second].into_iter().collect();
    if holders != expected {
        return Err(format!("the tasks run on {holders:?}"));
    }
    Ok(())
}

fn arrange_runner_runs_task(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let (runner_name, title) = captured_pair(captures)?;
    world.start_task_on(&runner_name, &title).map(|_step| ())
}

fn is_task_running_on(
    world: &mut RunnersWorld,
    runner_name: &str,
    title: &str,
) -> Result<bool, String> {
    let device_id = world.device_id_of(runner_name)?;
    let task = world.task(title)?.clone();
    let run = show_run(world.fleet()?, &task.run_id)?;
    let is_running = task
        .steps
        .iter()
        .any(|step| is_step_running_on(&run, &step.name, &device_id));
    Ok(is_running)
}

fn wait_until_runner_runs_task(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let (runner_name, title) = captured_pair(captures)?;
    let deadline = Instant::now() + CLAIM_LIMIT;
    while !is_task_running_on(world, &runner_name, &title)? {
        if Instant::now() >= deadline {
            let run_id = world.run_id(&title)?;
            let fleet = world.fleet()?;
            let run = show_run(fleet, &run_id)?;
            let runners = fleet.server.read_stored_state()?.runners;
            return Err(format!(
                "{runner_name} never ran {title}: {run} {runners:?}"
            ));
        }
        thread::sleep(RUNNING_CHECK_PAUSE);
    }
    Ok(())
}

fn check_runner_still_runs_task(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let (runner_name, title) = captured_pair(captures)?;
    if !is_task_running_on(world, &runner_name, &title)? {
        return Err(format!("{runner_name} no longer runs {title}"));
    }
    Ok(())
}

pub const TASK_STEPS: &[StepDefinition<RunnersWorld>] = &[
    StepDefinition {
        pattern: "the user starts the tasks {string} and {string}",
        handler: start_two_tasks,
    },
    StepDefinition {
        pattern: "the user starts the task {string}",
        handler: start_one_task,
    },
    StepDefinition {
        pattern: "both tasks are running at the same time",
        handler: check_both_running,
    },
    StepDefinition {
        pattern: "{string} runs one task and {string} runs the other",
        handler: check_one_task_each,
    },
    StepDefinition {
        pattern: "{string} runs the task {string}",
        handler: arrange_runner_runs_task,
    },
    StepDefinition {
        pattern: "the runner {string} runs the task {string}",
        handler: arrange_runner_runs_task,
    },
    StepDefinition {
        pattern: "{string} runs {string}",
        handler: wait_until_runner_runs_task,
    },
    StepDefinition {
        pattern: "{string} still runs {string}",
        handler: check_runner_still_runs_task,
    },
];
