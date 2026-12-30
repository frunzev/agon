use std::fs;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::support::json_text::read_text;
use crate::support::requirements::fleet_work::CLAIM_LIMIT;
use crate::support::requirements::link_steps::require_name;
use crate::support::requirements::project_files_world::{
    OpenedPlace, ProjectFilesWorld,
};
use crate::support::requirements::project_folder_steps::{
    COPY_OWNER_NAME, add_copy_on,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::task_file_agents::{
    commit_login_file, place_in_repository, read_task_branch, start_agent_of,
    task_title,
};
use crate::support::waiting::wait_for;

const PROJECT_NAME: &str = "api";
const CHANGED_TEXT: &str = "fn log_in() { check_password(); }";
const LOGIN_CODE_REQUEST: &str = "Open the login code";
const OPEN_FILE_TOOL: &str = "open_file";
const OUTSIDE_PROJECT: &str = "the file is outside the project";
const HOME_PREFIX: &str = "~/";

fn change_file_on_task_branch(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    let path = captured(captures, 1)?;
    commit_login_file(world, PROJECT_NAME, &path)?;
    start_agent_of(world, &title)?;
    let branch = read_task_branch(world)?;
    if !branch.contains(&captured(captures, 2)?) {
        return Err(format!("the task works on {branch}"));
    }

    let agent_path = place_in_repository(world, &path)?;
    let write = json!({
        "order": "write_file",
        "path": agent_path,
        "text": CHANGED_TEXT,
    });
    world.agents.order(&title, &write)?;
    let changed_file = world.agents.agent(&title)?.folder.join(agent_path);
    wait_for(CLAIM_LIMIT, "the agent to change the file", || {
        let text = fs::read_to_string(&changed_file).unwrap_or_default();
        Ok((text == CHANGED_TEXT).then_some(()))
    })
}

fn open_from_task(
    world: &mut ProjectFilesWorld,
    path: &str,
) -> Result<(), String> {
    let project_name = world.last_project_name()?;
    let branch = read_task_branch(world)?;
    world.open_as_user(&project_name, &branch, OpenedPlace::File(path))
}

fn require_changed_text(world: &ProjectFilesWorld) -> Result<(), String> {
    let shown = read_text(&world.read_answer()?, "/preview/text")?;
    require_name(&shown, CHANGED_TEXT)
}

fn open_file_from_task(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    require_name(&captured(captures, 1)?, &task_title(world)?)?;
    open_from_task(world, &captured(captures, 0)?)
}

fn check_changed_text_shown(
    world: &mut ProjectFilesWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    require_changed_text(world)
}

fn commit_login_code(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let project_name = captured(captures, 0)?;
    let path = captured(captures, 1)?;
    commit_login_file(world, &project_name, &path)?;
    world.last_file = Some(path);
    Ok(())
}

fn ask_agent_to_open(
    world: &mut ProjectFilesWorld,
    request: &str,
    path_named_by_agent: &str,
) -> Result<(), String> {
    let title = task_title(world)?;
    let agents = &mut world.agents;
    agents.send_message(&title, request)?;
    agents.wait_until_heard(&title, &json!({ "message": request }))?;
    let answer = format!("OPEN FILE: {path_named_by_agent}");
    agents.order(&title, &json!({ "order": "say", "text": answer }))
}

fn ask_for_login_code(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    start_agent_of(world, &captured(captures, 0)?)?;
    let path = world.last_file.clone().ok_or("no login code is placed")?;
    let agent_path = place_in_repository(world, &path)?;
    ask_agent_to_open(world, LOGIN_CODE_REQUEST, &agent_path)
}

fn ask_for_named_file(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let path = captured(captures, 0)?;
    let agent_path = match path.strip_prefix(HOME_PREFIX) {
        Some(path_in_home) => {
            let runner = world.fleet()?.runner(COPY_OWNER_NAME)?;
            let home_path = runner.home.path().join(path_in_home);
            home_path.display().to_string()
        }
        None => place_in_repository(world, &path)?,
    };
    ask_agent_to_open(world, &format!("Open {path}"), &agent_path)
}

fn list_opened_paths(run: &Value) -> Vec<String> {
    let mut opened_paths = Vec::new();
    for line in run["log"].as_array().into_iter().flatten() {
        let call = &line["tool_call"];
        if call["tool"] == OPEN_FILE_TOOL {
            let path = call["input"].as_str().unwrap_or_default();
            opened_paths.push(path.to_owned());
        }
    }
    opened_paths
}

fn wait_for_opened_file(
    world: &mut ProjectFilesWorld,
    path: &str,
) -> Result<(), String> {
    let title = task_title(world)?;
    let shown_path = place_in_repository(world, path)?;
    wait_for(CLAIM_LIMIT, "the file to open beside the chat", || {
        let run = world.agents.read_run(&title)?;
        let is_open = list_opened_paths(&run).contains(&shown_path);
        Ok(is_open.then_some(()))
    })
}

fn check_side_panel_opened(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    wait_for_opened_file(world, &captured(captures, 0)?)
}

fn check_side_panel_shows_change(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let path = captured(captures, 0)?;
    wait_for_opened_file(world, &path)?;
    open_from_task(world, &path)?;
    require_changed_text(world)
}

fn start_chat(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    add_copy_on(world, PROJECT_NAME, COPY_OWNER_NAME)?;
    start_agent_of(world, &captured(captures, 0)?)
}

fn check_outside_file_named(
    world: &mut ProjectFilesWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = task_title(world)?;
    world.agents.wait_for_agent_text(&title, OUTSIDE_PROJECT)
}

fn check_no_file_opened(
    world: &mut ProjectFilesWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = task_title(world)?;
    world.agents.wait_for_agent_text(&title, OUTSIDE_PROJECT)?;
    let opened_paths = list_opened_paths(&world.agents.read_run(&title)?);
    if !opened_paths.is_empty() {
        return Err(format!("the agent opened {opened_paths:?}"));
    }
    Ok(())
}

pub const TASK_FILE_STEPS: &[StepDefinition<ProjectFilesWorld>] = &[
    StepDefinition {
        pattern: "the agent of {string} changed {string} on {string}",
        handler: change_file_on_task_branch,
    },
    StepDefinition {
        pattern: "the user opens {string} from the task {string}",
        handler: open_file_from_task,
    },
    StepDefinition {
        pattern: "the app shows the changed {string}",
        handler: check_changed_text_shown,
    },
    StepDefinition {
        pattern: "the project {string} handles login in the file {string}",
        handler: commit_login_code,
    },
    StepDefinition {
        pattern: "the user asks the agent of {string} to open the login code",
        handler: ask_for_login_code,
    },
    StepDefinition {
        pattern: "the user asks it to open {string}",
        handler: ask_for_named_file,
    },
    StepDefinition {
        pattern: "the agent opens {string} in the side panel",
        handler: check_side_panel_opened,
    },
    StepDefinition {
        pattern: "the side panel shows the changed {string}",
        handler: check_side_panel_shows_change,
    },
    StepDefinition {
        pattern: "the user chats with the agent of the task {string}",
        handler: start_chat,
    },
    StepDefinition {
        pattern: "no file opens",
        handler: check_no_file_opened,
    },
    StepDefinition {
        pattern: "the agent says the file is outside the project",
        handler: check_outside_file_named,
    },
];
