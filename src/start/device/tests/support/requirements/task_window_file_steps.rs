use std::fs;
use std::path::PathBuf;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::support::error_description::describe;
use crate::support::git_origin::run_git;
use crate::support::json_text::read_text;
use crate::support::requirements::agent_runs::FILES_HEADING;
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::task_agents::find_repository_folder;
use crate::support::requirements::task_window_world::TaskWindowWorld;

pub const SENT_CONTENTS: &[u8] = &[0x89, b'P', b'N', b'G', 0, b'\n', 0xff];
const NO_FILE_SENT: &str = "no file was sent";

pub fn attach_file_to(
    fleet: &Fleet,
    text: &str,
    file_name: &str,
    contents: &[u8],
) -> Result<String, String> {
    let run_command = |command: &Value| fleet.run(command);
    let workspace_id = &fleet.workspace_id;
    attach_file_through(&run_command, workspace_id, text, file_name, contents)
}

pub fn attach_file_through(
    run_command: &dyn Fn(&Value) -> Result<Value, String>,
    workspace_id: &str,
    text: &str,
    file_name: &str,
    contents: &[u8],
) -> Result<String, String> {
    let folder = tempfile::tempdir().map_err(describe)?;
    let path = folder.path().join(file_name);
    fs::write(&path, contents).map_err(describe)?;
    let file = run_command(&json!({
        "command": "attach_file",
        "workspace_id": workspace_id,
        "path": path,
    }))?;

    let name = read_text(&file, "/name")?;
    let id = read_text(&file, "/id")?;
    Ok(format!("{text}{FILES_HEADING}- {name} (agon-file:{id})"))
}

pub fn find_place(prompt: &str, file_name: &str) -> Option<String> {
    let opening = format!("- {file_name} (");
    let place = prompt
        .lines()
        .find_map(|line| line.strip_prefix(&opening)?.strip_suffix(')'));
    place.map(str::to_owned)
}

pub fn send_file(
    world: &mut TaskWindowWorld,
    text: &str,
    file_name: &str,
) -> Result<(), String> {
    let title = world.last_title()?;
    let fleet = world.agents.fleet()?;
    let message = attach_file_to(fleet, text, file_name, SENT_CONTENTS)?;
    world.sent_text = Some(text.to_owned());
    world.agents.send_message(&title, &message)
}

pub fn read_heard_place(
    world: &mut TaskWindowWorld,
    file_name: &str,
) -> Result<String, String> {
    let title = world.last_title()?;
    let text = world.sent_text.clone().ok_or(NO_FILE_SENT)?;
    let heard = world.agents.wait_for_message(&title, &text)?;
    find_place(&heard, file_name)
        .ok_or_else(|| format!("the agent heard {heard:?}"))
}

fn write_message_with_file(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    send_file(world, &captured(captures, 0)?, &captured(captures, 1)?)
}

fn check_agent_can_open(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let place = read_heard_place(world, &captured(captures, 0)?)?;
    let contents = fs::read(PathBuf::from(place)).map_err(describe)?;
    if contents != SENT_CONTENTS {
        return Err(format!("the agent opened {contents:?}"));
    }
    Ok(())
}

fn finish_after_hearing(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    let text = world.sent_text.clone().ok_or(NO_FILE_SENT)?;
    world.agents.wait_for_message(&title, &text)?;
    world.agents.order(&title, &json!({ "order": "finish" }))?;
    world.agents.wait_for_run_status(&title, "done")?;
    Ok(())
}

fn check_changes_lack_file(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let folder = world.agents.agent(&captured(captures, 0)?)?.folder;
    let repository = folder.join(find_repository_folder(&folder)?);
    let committed = run_git(&repository, &["ls-files"])?;
    let changed = run_git(&repository, &["status", "--porcelain"])?;
    let file_name = captured(captures, 1)?;
    if committed.contains(&file_name) || changed.contains(&file_name) {
        return Err(format!("{file_name} is in {committed} {changed}"));
    }
    Ok(())
}

pub const TASK_WINDOW_FILE_STEPS: &[StepDefinition<TaskWindowWorld>] = &[
    StepDefinition {
        pattern: "the user writes {string} with the file {string} in the chat box",
        handler: write_message_with_file,
    },
    StepDefinition {
        pattern: "it can open {string} exactly as the user sent it",
        handler: check_agent_can_open,
    },
    StepDefinition {
        pattern: "the agent of {string} finishes",
        handler: finish_after_hearing,
    },
    StepDefinition {
        pattern: "the changes of {string} do not hold {string}",
        handler: check_changes_lack_file,
    },
];
