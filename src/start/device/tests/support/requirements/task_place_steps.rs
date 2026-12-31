use std::collections::BTreeMap;
use std::path::Path;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::support::requirements::agent_programs::install_program;
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::fleet_work::{
    CLAIM_LIMIT, TASK_DETAILS, create_signed_workflow, find_step, show_run,
};
use crate::support::requirements::fleet_workflows::{
    create_described_task, describe_task_with_workflow, start_created_task,
};
use crate::support::requirements::listed_runners::{
    list_runners, wait_for_runner_online,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::runners_world::{RunnersWorld, StartedTask};
use crate::support::waiting::wait_for;

pub const DOCKER_LABEL: &str = "In Docker";
pub const THIS_COMPUTER_LABEL: &str = "On this computer";
const PLACES: [(&str, &str); 2] = [
    (DOCKER_LABEL, "container"),
    (THIS_COMPUTER_LABEL, "local_process"),
];
const CONTAINER_ENGINES: [&str; 2] = ["docker", "podman"];
const FAKE_ENGINE: &str = "#!/bin/sh
[ \"$1\" = run ] || exit 0
case \"$*\" in *\" --entrypoint \"*) echo 127.0.0.1:1 ;; esac
while [ -e \"$0\" ]; do
  sleep 0.1
done
";
const SILENT_ENGINE: &str = "#!/bin/sh
sleep 30
: > \"$HOME/docker-answered\"
";
const LATE_ANSWER_NAME: &str = "docker-answered";

pub fn read_place(label: &str) -> Result<&'static str, String> {
    for (place_label, place) in PLACES {
        if place_label == label {
            return Ok(place);
        }
    }
    Err(format!("agents run in no place called {label}"))
}

fn install_engines(home: &Path, script: &str) -> Result<(), String> {
    for engine in CONTAINER_ENGINES {
        install_program(home, engine, script)?;
    }
    Ok(())
}

pub fn wait_for_only_offer(
    fleet: &Fleet,
    device_id: &str,
    place: &str,
) -> Result<(), String> {
    wait_for(CLAIM_LIMIT, "the runner to offer its place", || {
        let listed = list_runners(fleet)?;
        let is_offered = listed.iter().any(|entry| {
            let runner = &entry["runner"];
            let offers_place = runner["offers"] == json!([place]);
            runner["device_id"] == device_id && offers_place
        });
        Ok(is_offered.then_some(()))
    })
}

pub fn choose_only_offer(
    fleet: &mut Fleet,
    runner_name: &str,
    place: &str,
) -> Result<(), String> {
    let device_id = fleet.runner(runner_name)?.device_id.clone();
    wait_for_runner_online(fleet, &device_id)?;
    let choice = json!({
        "command": "choose_agent_offers",
        "offers": [place],
        "accepts_danger": true,
    });
    fleet.run_on_machine(runner_name, &choice)?;
    wait_for_only_offer(fleet, &device_id, place)
}

fn offer_only_place(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let place = read_place(&captured(captures, 1)?)?;
    world.pair_runner(&runner_name)?;

    let fleet = world.fleet()?;
    let home = fleet.runner(&runner_name)?.home.path();
    install_engines(home, FAKE_ENGINE)?;
    choose_only_offer(fleet, &runner_name, place)
}

fn silence_docker(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    world.pair_runner(&runner_name)?;
    let fleet = world.fleet()?;
    install_engines(fleet.runner(&runner_name)?.home.path(), SILENT_ENGINE)
}

fn offer_two_places(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let first_place = read_place(&captured(captures, 1)?)?;
    let second_place = read_place(&captured(captures, 2)?)?;
    let device_id = world.device_id_of(&runner_name)?;
    let fleet = world.fleet()?;
    wait_for_runner_online(fleet, &device_id)?;

    let choice = json!({
        "command": "choose_agent_offers",
        "offers": [first_place, second_place],
        "accepts_danger": true,
    });
    fleet.run_on_machine(&runner_name, &choice)?;

    let home = fleet.runner(&runner_name)?.home.path();
    if home.join(LATE_ANSWER_NAME).exists() {
        return Err("the app waited until Docker answered".to_owned());
    }
    Ok(())
}

fn start_placed_task(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    let place = read_place(&captured(captures, 1)?)?;
    let steps = vec![world.plan_only_step()];

    let fleet = world.fleet()?;
    let workflow_id = create_signed_workflow(fleet, &steps)?;
    let mut task =
        describe_task_with_workflow(fleet, &title, TASK_DETAILS, &workflow_id);
    task["agent_place"] = json!(place);
    let task_id = create_described_task(fleet, &task)?;
    let run_id = start_created_task(fleet, &task_id)?;

    let started = StartedTask {
        run_id,
        steps,
        labels: BTreeMap::new(),
    };
    world.tasks.insert(title, started);
    Ok(())
}

fn check_task_waits(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    let task = world.task(&title)?.clone();
    let run = show_run(world.fleet()?, &task.run_id)?;
    for step in &task.steps {
        let shown = find_step(&run, &step.name);
        if shown.is_none_or(|shown| shown["status"] != "waiting") {
            return Err(format!("{title} does not wait: {run}"));
        }
    }
    Ok(())
}

pub const PLACE_STEPS: &[StepDefinition<RunnersWorld>] = &[
    StepDefinition {
        pattern: "the runner {string} runs agents only {string}",
        handler: offer_only_place,
    },
    StepDefinition {
        pattern: "Docker on {string} does not answer",
        handler: silence_docker,
    },
    StepDefinition {
        pattern: "the runner {string} runs agents {string} and {string}",
        handler: offer_two_places,
    },
    StepDefinition {
        pattern: "the user starts the task {string} that runs {string}",
        handler: start_placed_task,
    },
    StepDefinition {
        pattern: "the task {string} still waits for a runner",
        handler: check_task_waits,
    },
];
