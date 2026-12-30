use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::support::json_text::read_text;
use crate::support::requirements::agon_items::{
    create_workflow_command, describe_step,
};
use crate::support::requirements::approvals_world::ask_to_push;
use crate::support::requirements::fleet_workflows::{
    create_task_with_workflow, sign_workflow, start_created_task,
};
use crate::support::requirements::listed_runners::list_runners;
use crate::support::requirements::notifications_world::NotificationsWorld;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::runners_world::convert_label_to_step_name;
use crate::support::requirements::task_agents::ASKING_POLICY;

const PERSON_STEP_ID: &str = "00000000-0000-0000-0000-000000000001";
const PERSON_QUESTION: &str = "Which version is released?";
const TASK_DETAILS: &str = "Release the app";

fn reach_person_step(
    world: &mut NotificationsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    let step_name = convert_label_to_step_name(&captured(captures, 1)?);
    world.fleet()?;
    world.start_listening()?;

    let fleet = world.fleet()?;
    let mut step = describe_step(PERSON_STEP_ID, &step_name, PERSON_QUESTION);
    step["step_kind"] = json!("person");
    let flow_name = convert_label_to_step_name(&title);
    let create = create_workflow_command(fleet, &flow_name, &[step]);
    let created = fleet.run(&create)?;
    let workflow_id = read_text(&created, "/workflow/id")?;
    sign_workflow(fleet, &workflow_id)?;
    let task_id =
        create_task_with_workflow(fleet, &title, TASK_DETAILS, &workflow_id)?;
    start_created_task(fleet, &task_id)?;
    Ok(())
}

fn check_no_runner_online(
    world: &mut NotificationsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runners = list_runners(world.fleet()?)?;
    if !runners.is_empty() {
        return Err(format!("the runners {runners:?} are listed"));
    }
    Ok(())
}

fn start_task(
    world: &mut NotificationsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    world.start_listening()?;
    world.agents.save_task(&title, &json!(ASKING_POLICY))?;
    world.agents.queue_run(&title)
}

fn ask_to_push_to_branch(
    world: &mut NotificationsWorld,
    captures: &StepCaptures,
    table: &DataTable,
) -> Result<(), String> {
    save_asking_task(world, captures, table)?;
    let title = world.last_title()?;
    world.agents.start_agent(&title)?;
    world.start_listening()?;
    ask_to_push(&mut world.agents, &title, &captured(captures, 1)?)?;
    Ok(())
}

fn save_asking_task(
    world: &mut NotificationsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    world.agents.save_task(&title, &json!(ASKING_POLICY))?;
    world.last_title = Some(title);
    Ok(())
}

fn ask_to_run_command(
    world: &mut NotificationsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    world.agents.start_agent(&title)?;
    world.start_listening()?;
    let command = captured(captures, 0)?;
    let run = json!({ "order": "run_command", "command": command });
    world.agents.order(&title, &run)
}

pub const TASK_NOTIFICATION_STEPS: &[StepDefinition<NotificationsWorld>] = &[
    StepDefinition {
        pattern: "the task {string} reaches the person step {string}",
        handler: reach_person_step,
    },
    StepDefinition {
        pattern: "no runner is online",
        handler: check_no_runner_online,
    },
    StepDefinition {
        pattern: "the user starts the task {string}",
        handler: start_task,
    },
    StepDefinition {
        pattern: "the agent of {string} asks to push to {string}",
        handler: ask_to_push_to_branch,
    },
    StepDefinition {
        pattern: "the task {string} asks before risky actions",
        handler: save_asking_task,
    },
    StepDefinition {
        pattern: "its agent asks to run {string}",
        handler: ask_to_run_command,
    },
];
