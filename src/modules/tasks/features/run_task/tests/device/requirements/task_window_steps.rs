use orchestration_requirements::feature_model::{DataTable, Feature};
use orchestration_requirements::scenario_running::{
    StepDefinition, run_tagged_scenarios,
};
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use super::agent_handover_steps::AGENT_HANDOVER_STEPS;
use super::late_message_steps::LATE_MESSAGE_STEPS;
use super::lost_chat_steps::LOST_CHAT_STEPS;
use super::stopped_agent_steps::STOPPED_AGENT_STEPS;
use super::unread_flood_steps::UNREAD_FLOOD_STEPS;
use crate::start_task::device::requirements::renamed_task_steps::RENAMED_TASK_STEPS;
use crate::support::error_description::describe;
use crate::support::requirements::agent_message_steps::AGENT_MESSAGE_STEPS;
pub use crate::support::requirements::bound_features::TASK_WINDOW_FEATURE;
use crate::support::requirements::bound_features::{
    RUNNER_TAG, SERVER_TAG, load_bound_rules,
};
use crate::support::requirements::machine_communication_steps::join_step_tables;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::slash_command_steps::SLASH_COMMAND_STEPS;
use crate::support::requirements::task_agents::find_repository_folder;
use crate::support::requirements::task_window_file_steps::TASK_WINDOW_FILE_STEPS;
use crate::support::requirements::task_window_picture_steps::TASK_WINDOW_PICTURE_STEPS;
use crate::support::requirements::task_window_world::TaskWindowWorld;
use crate::support::requirements::unanswered_push_steps::UNANSWERED_PUSH_STEPS;

const EDIT_TOOL: &str = "Edit";
const EDITING_OPENING: &str = "Editing ";
const EXTRA_LINES: u64 = 8;
const LIVE_TRIES: usize = 3;

pub fn place_path_in_repository(
    world: &TaskWindowWorld,
    path: &str,
) -> Result<String, String> {
    let folder = world.agents.agent(&world.last_title()?)?.folder;
    let repository_folder = find_repository_folder(&folder)?;
    Ok(format!("{repository_folder}/{path}"))
}

fn describe_line(number: u64) -> String {
    format!("line {number}")
}

fn describe_changed_line(number: u64) -> String {
    format!("changed line {number}")
}

fn describe_edit(path: &str, old_text: &str, new_text: &str) -> Value {
    json!({
        "order": "edit_file",
        "path": path,
        "old": old_text,
        "new": new_text,
    })
}

fn shows_change(
    line: &Value,
    path: &str,
    old_text: &str,
    new_text: &str,
) -> bool {
    let diff = &line["tool_output"]["file_diffs"][0];
    let shown_change = diff["patch"].as_str().unwrap_or_default();
    let expected_change = format!("-{old_text}\n+{new_text}");
    diff["path"] == path && shown_change.contains(&expected_change)
}

fn compose_numbered_lines(line_count: u64) -> String {
    let mut text = String::new();
    for number in 1..=line_count {
        text.push_str(&describe_line(number));
        text.push('\n');
    }
    text
}

fn open_task(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.open_task(&captured(captures, 0)?)
}

fn find_edited_place(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
) -> Result<(String, String), String> {
    let title = world.last_title()?;
    let path = place_path_in_repository(world, &captured(captures, 0)?)?;
    Ok((title, path))
}

fn start_editing(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let (title, path) = find_edited_place(world, captures)?;
    let edit =
        describe_edit(&path, &describe_line(1), &describe_changed_line(1));
    world.agents.order(&title, &edit)
}

fn check_editing_shows(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let sentence = captured(captures, 0)?;
    let path = sentence
        .strip_prefix(EDITING_OPENING)
        .ok_or("the sentence names no edit")?;
    let shown_path = place_path_in_repository(world, path)?;
    world.check_line_shows_live(|line| {
        let call = &line["tool_call"];
        call["tool"] == EDIT_TOOL
            && call["file_changes"][0]["path"] == shown_path.as_str()
    })
}

fn check_still_working(
    world: &mut TaskWindowWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    world.agents.wait_for_run_status(&title, "running")?;
    Ok(())
}

fn change_line(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let (title, path) = find_edited_place(world, captures)?;
    let number = read_line_number(captures)?;
    let write = json!({
        "order": "write_file",
        "path": path,
        "text": compose_numbered_lines(number + EXTRA_LINES),
    });
    world.agents.order(&title, &write)?;
    world.wait_for_line(|line| {
        line["tool_output"]["file_diffs"][0]["path"] == path.as_str()
    })?;
    let edit = describe_edit(
        &path,
        &describe_line(number),
        &describe_changed_line(number),
    );
    world.agents.order(&title, &edit)?;
    world.edited_path = Some(path);
    Ok(())
}

fn read_line_number(captures: &StepCaptures) -> Result<u64, String> {
    let number = captures.numbers.first().copied();
    number.ok_or_else(|| "the step names no line".to_owned())
}

fn check_diff_shows(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let number = read_line_number(captures)?;
    let old_line = describe_line(number);
    let new_line = describe_changed_line(number);
    let path = world.edited_path.clone().ok_or("no line was changed")?;
    let title = world.last_title()?;
    let undo = describe_edit(&path, &new_line, &old_line);
    let change = describe_edit(&path, &old_line, &new_line);
    let is_change =
        |line: &Value| shows_change(line, &path, &old_line, &new_line);

    for _ in 1..LIVE_TRIES {
        if world.check_line_shows_live(is_change).is_ok() {
            return Ok(());
        }
        world.agents.order(&title, &undo)?;
        world.wait_for_line(|line| {
            shows_change(line, &path, &new_line, &old_line)
        })?;
        world.agents.order(&title, &change)?;
    }
    world.check_line_shows_live(is_change)
}

const LIVE_CHANGE_STEPS: &[StepDefinition<TaskWindowWorld>] = &[
    StepDefinition {
        pattern: "the user has the task {string} open",
        handler: open_task,
    },
    StepDefinition {
        pattern: "its agent starts editing {string}",
        handler: start_editing,
    },
    StepDefinition {
        pattern: "the task window shows {string} within 2 seconds",
        handler: check_editing_shows,
    },
    StepDefinition {
        pattern: "its agent is still working",
        handler: check_still_working,
    },
    StepDefinition {
        pattern: "the agent changes line {int} of {string}",
        handler: change_line,
    },
    StepDefinition {
        pattern: "the diff of line {int} shows within 2 seconds",
        handler: check_diff_shows,
    },
];

pub fn list_task_window_steps() -> Vec<StepDefinition<TaskWindowWorld>> {
    join_step_tables(&[
        LIVE_CHANGE_STEPS,
        AGENT_MESSAGE_STEPS,
        LATE_MESSAGE_STEPS,
        STOPPED_AGENT_STEPS,
        AGENT_HANDOVER_STEPS,
        UNANSWERED_PUSH_STEPS,
        SLASH_COMMAND_STEPS,
        TASK_WINDOW_FILE_STEPS,
        TASK_WINDOW_PICTURE_STEPS,
        LOST_CHAT_STEPS,
        RENAMED_TASK_STEPS,
        UNREAD_FLOOD_STEPS,
    ])
}

pub fn load_task_window_feature() -> Result<Feature, String> {
    load_bound_rules(TASK_WINDOW_FEATURE)
}

#[test]
fn task_window_runner_scenarios_pass() -> Result<(), String> {
    let feature = load_task_window_feature()?;
    let steps = list_task_window_steps();
    let create_world = TaskWindowWorld::default;
    run_tagged_scenarios(&feature, RUNNER_TAG, &steps, create_world)
        .map_err(describe)
}

#[test]
fn task_window_server_scenarios_pass() -> Result<(), String> {
    let feature = load_task_window_feature()?;
    let steps = list_task_window_steps();
    let create_world = TaskWindowWorld::default;
    run_tagged_scenarios(&feature, SERVER_TAG, &steps, create_world)
        .map_err(describe)
}
