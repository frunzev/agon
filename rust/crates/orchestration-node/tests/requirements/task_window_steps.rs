use orchestration_requirements::feature_model::{DataTable, Feature};
use orchestration_requirements::requirement_files::load_requirement_feature;
use orchestration_requirements::scenario_running::{
    StepDefinition, run_tagged_scenarios,
};
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::agent_message_steps::AGENT_MESSAGE_STEPS;
use crate::bound_features::RUNNER_TAG;
use crate::fleet_text::describe;
use crate::lost_chat_steps::LOST_CHAT_STEPS;
use crate::machine_communication_steps::join_step_tables;
use crate::runners_steps::captured;
use crate::slash_command_steps::SLASH_COMMAND_STEPS;
use crate::task_agents::find_repository_folder;
use crate::task_window_file_steps::TASK_WINDOW_FILE_STEPS;
use crate::task_window_world::TaskWindowWorld;

pub const TASK_WINDOW_FEATURE: &str = "task-window.feature";
const EDIT_TOOL: &str = "Edit";
const EDITING_OPENING: &str = "Editing ";
const EXTRA_LINES: u64 = 8;

fn place_path_in_repository(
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
    let edit = json!({
        "order": "edit_file",
        "path": path,
        "old": describe_line(1),
        "new": describe_changed_line(1),
    });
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
    world.wait_for_first_diff(&path)?;
    let edit = json!({
        "order": "edit_file",
        "path": path,
        "old": describe_line(number),
        "new": describe_changed_line(number),
    });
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
    let expected_change = format!("-{old_line}\n+{new_line}");
    let path = world.edited_path.clone().ok_or("no line was changed")?;
    world.check_line_shows_live(|line| {
        let diff = &line["tool_output"]["file_diffs"][0];
        let shown_change = diff["patch"].as_str().unwrap_or_default();
        diff["path"] == path.as_str()
            && shown_change.contains(&expected_change)
    })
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
        SLASH_COMMAND_STEPS,
        TASK_WINDOW_FILE_STEPS,
        LOST_CHAT_STEPS,
    ])
}

pub fn load_task_window_feature() -> Result<Feature, String> {
    load_requirement_feature(TASK_WINDOW_FEATURE).map_err(describe)
}

#[test]
fn task_window_runner_scenarios_pass() -> Result<(), String> {
    let feature = load_task_window_feature()?;
    let steps = list_task_window_steps();
    let create_world = TaskWindowWorld::default;
    run_tagged_scenarios(&feature, RUNNER_TAG, &steps, create_world)
        .map_err(describe)
}
