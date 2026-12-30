use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::support::json_text::read_text;
use crate::support::requirements::agon_edits::plan_runner_change;
use crate::support::requirements::agon_items::{
    PROJECT_KIND, TASK_KIND, WORKFLOW_KIND, create_workflow_command,
    describe_step, find_item, list_command, name_item,
};
use crate::support::requirements::agon_talk::{plan_answer, write_note};
use crate::support::requirements::fleet_work::write_agent_request;
use crate::support::requirements::fleet_workflows::sign_workflow;
use crate::support::requirements::main_agent_world::{
    MainAgentWorld, NamedItem,
};
use crate::support::requirements::runners_steps::captured;

pub const DESIGN_NAME: &str = "ship-app";
pub const DESIGNED_STEPS: [(&str, &str, &str); 3] = [
    (
        "00000000-0000-0000-0000-000000000001",
        "build",
        "Build the app",
    ),
    (
        "00000000-0000-0000-0000-000000000002",
        "test",
        "Run all tests",
    ),
    (
        "00000000-0000-0000-0000-000000000003",
        "ship",
        "Publish the app",
    ),
];
const BUILDER_STEP_ID: &str = "00000000-0000-0000-0000-000000000004";
const FAIL_REQUEST_FILE_NAME: &str = "fail-request";
pub const RELEASED_TASK_TITLE: &str = "Run Release";
const LAST_ANSWER: &str = "worked on it";

pub fn design_workflow(
    world: &mut MainAgentWorld,
    request: &str,
) -> Result<(), String> {
    let mut steps = Vec::new();
    let mut explanations = Vec::new();
    for (id, name, task) in DESIGNED_STEPS {
        steps.push(describe_step(id, name, task));
        explanations.push(format!("{name}: {task}"));
    }
    let creation =
        create_workflow_command(world.fleet()?, DESIGN_NAME, &steps);
    let created = world.watch_commands(request, &[creation])?;
    let note = write_note(&json!({ "results": created }));
    world.hear_words(&note, &explanations.join(". "))
}

pub fn set_step_runner(
    world: &mut MainAgentWorld,
    request: &str,
    step_name: &str,
    runner_name: &str,
) -> Result<(), String> {
    let fleet = world.fleet()?;
    let look_ups = [
        list_command(fleet, WORKFLOW_KIND),
        json!({ "command": "list_devices" }),
    ];
    let listings = world.watch_commands(request, &look_ups)?;
    let label = world.known_item()?.label;
    let workflow = find_item(WORKFLOW_KIND, &listings[0], &label)?;
    let device_id = find_device(&listings[1], runner_name)?;
    let change =
        plan_runner_change(world.fleet()?, &workflow, step_name, &device_id)?;
    let note = write_note(&json!({ "results": listings }));
    world.watch_commands(&note, &[change])?;
    Ok(())
}

fn find_device(listing: &Value, name: &str) -> Result<String, String> {
    let entries = listing.as_array().cloned().unwrap_or_default();
    let mut devices = entries.iter().map(|entry| &entry["device"]);
    let device = devices.find(|device| device["name"] == name);
    let device = device.ok_or_else(|| format!("{name} is not listed"))?;
    read_text(device, "/id")
}

pub fn start_workflow_in_project(
    world: &mut MainAgentWorld,
    request: &str,
    project_name: &str,
) -> Result<(), String> {
    let workflow_label = world.known_item()?.label;
    world.save_item(PROJECT_KIND, project_name)?;
    let workflow = world.find_saved_item(WORKFLOW_KIND, &workflow_label)?;
    let fleet = world.fleet()?;
    sign_workflow(fleet, &read_text(&workflow, "/id")?)?;

    let look_ups = [
        list_command(fleet, WORKFLOW_KIND),
        list_command(fleet, PROJECT_KIND),
    ];
    let workspace_id = fleet.workspace_id.clone();
    let listings = world.watch_commands(request, &look_ups)?;
    let workflow = find_item(WORKFLOW_KIND, &listings[0], &workflow_label)?;
    let project = find_item(PROJECT_KIND, &listings[1], project_name)?;
    let note = write_note(&json!({ "results": listings }));
    let start = json!({
        "command": "create_task",
        "start": "now",
        "task": {
            "workspace_id": workspace_id,
            "project_id": project["id"],
            "title": RELEASED_TASK_TITLE,
            "details": request,
            "doer": { "kind": "workflow", "workflow_id": workflow["id"] },
            "runs_on": { "kind": "any_free_runner" },
            "agent_place": "local_process",
            "skills": [],
            "uses_automatic_skills": true,
            "approval_policy": null,
        },
    });
    world.watch_commands(&note, &[start])?;
    Ok(())
}

pub fn control_run(
    world: &mut MainAgentWorld,
    request: &str,
    command_name: &str,
    title: &str,
) -> Result<(), String> {
    let task_look_up = list_command(world.fleet()?, TASK_KIND);
    let listings = world.watch_commands(request, &[task_look_up])?;
    let task = find_item(TASK_KIND, &listings[0], title)?;
    let note = write_note(&json!({ "results": listings }));
    if command_name == "start_task" {
        let start = json!({ "command": command_name, "task_id": task["id"] });
        world.watch_commands(&note, &[start])?;
        return Ok(());
    }

    let run_look_up = json!({ "command": "list_runs", "task_id": task["id"] });
    let runs = world.watch_commands(&note, &[run_look_up])?;
    let run_note = write_note(&json!({ "results": runs }));
    let control =
        json!({ "command": command_name, "run_id": runs[0][0]["id"] });
    world.watch_commands(&run_note, &[control])?;
    Ok(())
}

pub fn start_open_item(
    world: &mut MainAgentWorld,
    request: &str,
) -> Result<(), String> {
    let message = world.add_open_page(request)?;
    let open_page = world.open_page.clone().ok_or("no page is open")?;
    let task_id = &open_page["item"]["id"];
    let start = json!({ "command": "start_task", "task_id": task_id });
    world.watch_commands(&message, &[start])?;
    Ok(())
}

fn pair_two_runners(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let fleet = world.fleet()?;
    fleet.pair_runner(&captured(captures, 0)?)?;
    fleet.pair_runner(&captured(captures, 1)?)
}

fn save_workflow_with_agent(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let label = captured(captures, 0)?;
    let step =
        describe_step(BUILDER_STEP_ID, &captured(captures, 1)?, "Build");
    let fleet = world.fleet()?;
    let name = name_item(WORKFLOW_KIND, &label);
    fleet.run(&create_workflow_command(fleet, &name, &[step]))?;
    world.known_item = Some(NamedItem {
        kind: WORKFLOW_KIND.to_owned(),
        label,
    });
    Ok(())
}

fn open_task_page(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    world.save_item(TASK_KIND, &title)?;
    let task = world.find_saved_item(TASK_KIND, &title)?;
    let item = json!({ "kind": TASK_KIND, "id": task["id"], "title": title });
    world.open_page = Some(json!({ "section": "Tasks", "item": item }));
    Ok(())
}

fn put_last_run_in_state(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    let state = captured(captures, 1)?;
    if state == "none" {
        return world.save_item(TASK_KIND, &title);
    }
    let task_agent = world.start_task_agent(&title)?;
    if state == "failed" {
        let fleet = world.fleet()?;
        let key = &task_agent.key;
        write_agent_request(fleet, key, FAIL_REQUEST_FILE_NAME, "")?;
        plan_answer(fleet, key, LAST_ANSWER)?;
        world.wait_for_run_status(&task_agent.run_id, "failed")?;
    }
    Ok(())
}

pub const RUN_STEPS: &[StepDefinition<MainAgentWorld>] = &[
    StepDefinition {
        pattern: "the runners {string} and {string} are paired",
        handler: pair_two_runners,
    },
    StepDefinition {
        pattern: "the workflow {string} has the agent {string}",
        handler: save_workflow_with_agent,
    },
    StepDefinition {
        pattern: "the user has the task {string} open",
        handler: open_task_page,
    },
    StepDefinition {
        pattern: "the last run of {string} is {word}",
        handler: put_last_run_in_state,
    },
];
