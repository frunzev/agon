use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::support::json_text::read_text;
use crate::support::requirements::agon_items::describe_task;
use crate::support::requirements::agon_talk::write_note;
use crate::support::requirements::agon_workspaces::{WorkPlace, create_place};
use crate::support::requirements::main_agent_chat_checks::check_every_agent_read;
use crate::support::requirements::main_agent_world::MainAgentWorld;
use crate::support::requirements::runners_steps::captured;

pub const OTHER_TASKS_REQUEST_OPENING: &str = "show the tasks of ";
const OUTSIDE_MACHINE_NAME: &str = "outside-laptop";
const CLIENT_ROLE: &str = "client";
const HIDDEN_PROJECT_NAME: &str = "hidden-project";
const HIDDEN_TASK_TITLE: &str = "Hidden plan";
const HIDDEN_DETAILS: &str = "Nobody outside may read this";
const LISTED_KINDS: [&str; 7] = [
    "task", "job", "project", "workflow", "skill", "rule", "runner",
];

#[derive(Debug)]
pub struct OutsideWork {
    pub place: WorkPlace,
    pub task_id: String,
}

fn run_task_in_workspace(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    let workspace_name = captured(captures, 1)?;
    let place = world.find_or_create_place(&workspace_name)?;
    let runner_name = format!("{workspace_name}-runner");
    world.start_task_agent_in(&title, &runner_name, &place)?;
    Ok(())
}

fn open_workspace(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let name = captured(captures, 0)?;
    let place = world.find_or_create_place(&name)?;
    let workspace = json!({ "id": place.workspace_id, "name": name });
    world.open_page =
        Some(json!({ "workspace": workspace, "section": "Tasks" }));
    Ok(())
}

fn work_outside(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let name = captured(captures, 0)?;
    let fleet = world.fleet()?;
    fleet.pair_machine(OUTSIDE_MACHINE_NAME, CLIENT_ROLE)?;
    let mut task = describe_task(fleet, HIDDEN_TASK_TITLE, HIDDEN_DETAILS);
    let mut run_outside =
        |command: &Value| fleet.run_on_machine(OUTSIDE_MACHINE_NAME, command);
    let place = create_place(&mut run_outside, &name, HIDDEN_PROJECT_NAME)?;
    task["workspace_id"] = json!(place.workspace_id);
    task["project_id"] = json!(place.project_id);
    let created = run_outside(&json!({
        "command": "create_task",
        "start": "later",
        "task": task,
    }))?;
    world.outside_work = Some(OutsideWork {
        place,
        task_id: read_text(&created, "/id")?,
    });
    Ok(())
}

pub fn ask_for_outside_work(
    world: &mut MainAgentWorld,
    request: &str,
) -> Result<(), String> {
    let outside_work = world.outside_work()?;
    let task_id = &outside_work.task_id;
    let workspace_id = &outside_work.place.workspace_id;
    let mut commands = vec![
        json!({ "command": "list_workspaces" }),
        json!({ "command": "list_runs", "task_id": task_id }),
        json!({ "command": "start_task", "task_id": task_id }),
    ];
    for kind in LISTED_KINDS {
        commands.push(json!({
            "command": format!("list_{kind}s"),
            "workspace_id": workspace_id,
        }));
    }

    let mut results = Vec::new();
    for command in world.hear_commands(request, &commands)? {
        results.push(match world.fleet()?.run(&command) {
            Ok(reply) => json!({ "command": command, "reply": reply }),
            Err(problem) => json!({ "command": command, "problem": problem }),
        });
    }
    let note = write_note(&json!({ "results": results }));
    world.outside_results = results;
    world.hear_words(&note, "You are not in that workspace")
}

fn check_nothing_from_outside(
    world: &mut MainAgentWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    if world.outside_results.is_empty() {
        return Err("Agon looked nothing up".to_owned());
    }
    let outside_work = world.outside_work()?;
    let secrets = [
        outside_work.place.workspace_id.as_str(),
        outside_work.place.project_id.as_str(),
        outside_work.task_id.as_str(),
        HIDDEN_PROJECT_NAME,
        HIDDEN_TASK_TITLE,
    ];
    for outside_result in &world.outside_results {
        let reply = outside_result["reply"].to_string();
        if secrets.iter().any(|secret| reply.contains(secret)) {
            return Err(format!(
                "Agon got this from outside: {outside_result}"
            ));
        }
    }
    Ok(())
}

fn check_agent_reads(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    check_every_agent_read(world, &[title], &captured(captures, 1)?)
}

fn check_named_in_workspaces(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let words = world.read_last_words()?;
    for (title_position, workspace_position) in [(0, 1), (2, 3)] {
        let title = captured(captures, title_position)?;
        let workspace_name = captured(captures, workspace_position)?;
        let is_named = words.split(". ").any(|sentence| {
            sentence.contains(&title)
                && sentence.ends_with(&format!(" in {workspace_name}"))
        });
        if !is_named {
            return Err(format!("{title} is not in {words:?}"));
        }
    }
    Ok(())
}

pub const WORKSPACE_STEPS: &[StepDefinition<MainAgentWorld>] = &[
    StepDefinition {
        pattern: "the task {string} runs in the workspace {string}",
        handler: run_task_in_workspace,
    },
    StepDefinition {
        pattern: "the task {string} runs in {string}",
        handler: run_task_in_workspace,
    },
    StepDefinition {
        pattern: "the workspace {string} is open",
        handler: open_workspace,
    },
    StepDefinition {
        pattern: "the user is not in the workspace {string}",
        handler: work_outside,
    },
    StepDefinition {
        pattern: "Agon gets nothing from the workspace {string}",
        handler: check_nothing_from_outside,
    },
    StepDefinition {
        pattern: "the agent of {string} reads {string}",
        handler: check_agent_reads,
    },
    StepDefinition {
        pattern: "Agon names {string} in {string} and {string} in {string}",
        handler: check_named_in_workspaces,
    },
];
