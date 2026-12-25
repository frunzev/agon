use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::agon_edits::copy_task;
use crate::agon_items::{TASK_KIND, find_item, list_command};
use crate::approvals_steps::check_command_ran;
use crate::approvals_world::{
    ApprovalsWorld, NEVER_ASKING_POLICY, wait_for_approval_of,
};
use crate::fleet::WORKSPACE_NAME;
use crate::runners_steps::captured;
use crate::task_agents::ASKING_POLICY;

fn check_saved_policy(
    world: &mut ApprovalsWorld,
    title: &str,
    policy: &str,
) -> Result<(), String> {
    let fleet = world.agents.fleet()?;
    let listing = fleet.run(&list_command(fleet, TASK_KIND))?;
    let task = find_item(TASK_KIND, &listing, title)?;
    if task["approval_policy"] != policy {
        return Err(format!("the task is saved as {task}"));
    }
    Ok(())
}

fn set_or_check_never_asking(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    if world.is_observing {
        return check_saved_policy(world, &title, NEVER_ASKING_POLICY);
    }
    world.save_task(&title, NEVER_ASKING_POLICY)
}

fn set_to_ask(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.save_task(&captured(captures, 0)?, ASKING_POLICY)
}

fn start_and_run(
    world: &mut ApprovalsWorld,
    title: &str,
    command: &str,
) -> Result<(), String> {
    world.agents.start_agent(title)?;
    world.run_command(title, command)
}

fn run_command_of_last_agent(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    start_and_run(world, &title, &captured(captures, 0)?)
}

fn run_command_of_named_agent(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    let command = captured(captures, 1)?;
    start_and_run(world, &title, &command)?;
    world.wait_until_command_ran(&title, &command)
}

fn check_nothing_asked(
    world: &mut ApprovalsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let asking_run_ids = world.list_asking_run_ids()?;
    if !asking_run_ids.is_empty() {
        return Err(format!("the runs {asking_run_ids:?} asked"));
    }
    Ok(())
}

fn place_two_tasks_in_project(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.two_titles = vec![captured(captures, 0)?, captured(captures, 1)?];
    Ok(())
}

fn run_command_of_both_agents(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let command = captured(captures, 0)?;
    for title in world.two_titles.clone() {
        start_and_run(world, &title, &command)?;
    }
    world.shared_command = Some(command);
    Ok(())
}

fn check_only_one_asks(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let asking_title = captured(captures, 0)?;
    let command = world.shared_command.clone().ok_or("nothing ran")?;
    for title in world.two_titles.clone() {
        let run_id = world.agents.run_id(&title)?;
        if title == asking_title {
            wait_for_approval_of(world.agents.fleet()?, &run_id)?;
        } else {
            world.wait_until_command_ran(&title, &command)?;
        }
    }
    let asking_run_id = world.agents.run_id(&asking_title)?;
    let asking_run_ids = world.list_asking_run_ids()?;
    if asking_run_ids != [asking_run_id] {
        return Err(format!("the runs {asking_run_ids:?} asked"));
    }
    Ok(())
}

fn set_workspace_to_ask(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let workspace_name = captured(captures, 0)?;
    if workspace_name != WORKSPACE_NAME {
        return Err(format!("no workspace is named {workspace_name}"));
    }
    let fleet = world.agents.fleet()?;
    fleet.run(&json!({
        "command": "change_workspace_approval_policy",
        "workspace_id": fleet.workspace_id,
        "approval_policy": ASKING_POLICY,
    }))?;
    Ok(())
}

fn tell_agon_to_never_ask(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.is_observing = true;
    let title = world.last_title()?;
    let message = captured(captures, 0)?;
    let fleet = world.agents.fleet()?;
    let listing = fleet.run(&list_command(fleet, TASK_KIND))?;
    let saved_task = find_item(TASK_KIND, &listing, &title)?;
    let mut task = copy_task(fleet, &saved_task);
    task["approval_policy"] = json!(NEVER_ASKING_POLICY);
    let update = json!({
        "command": "update_task",
        "task_id": saved_task["id"],
        "task": task,
    });
    world
        .talk
        .answer_with_commands(fleet, &message, &[update])?;
    Ok(())
}

pub const APPROVAL_SETTING_STEPS: &[StepDefinition<ApprovalsWorld>] = &[
    StepDefinition {
        pattern: "the task {string} is set to never ask",
        handler: set_or_check_never_asking,
    },
    StepDefinition {
        pattern: "its task {string} is set to never ask",
        handler: set_or_check_never_asking,
    },
    StepDefinition {
        pattern: "{string} is set to never ask",
        handler: set_or_check_never_asking,
    },
    StepDefinition {
        pattern: "the task {string} is set to ask",
        handler: set_to_ask,
    },
    StepDefinition {
        pattern: "{string} is set to ask",
        handler: set_to_ask,
    },
    StepDefinition {
        pattern: "its agent runs {string}",
        handler: run_command_of_last_agent,
    },
    StepDefinition {
        pattern: "the agent of {string} runs {string}",
        handler: run_command_of_named_agent,
    },
    StepDefinition {
        pattern: "{string} runs",
        handler: check_command_ran,
    },
    StepDefinition {
        pattern: "no approval is asked for",
        handler: check_nothing_asked,
    },
    StepDefinition {
        pattern: "the tasks {string} and {string} are in the project {string}",
        handler: place_two_tasks_in_project,
    },
    StepDefinition {
        pattern: "both agents run {string}",
        handler: run_command_of_both_agents,
    },
    StepDefinition {
        pattern: "only the agent of {string} asks for approval",
        handler: check_only_one_asks,
    },
    StepDefinition {
        pattern: "the workspace {string} is set to ask",
        handler: set_workspace_to_ask,
    },
    StepDefinition {
        pattern: "the user tells Agon {string}",
        handler: tell_agon_to_never_ask,
    },
];
