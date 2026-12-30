use std::time::Duration;

use agon_shared::ids::WorkspaceId;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::support::error_description::describe;
use crate::support::json_text::read_text;
use crate::support::requirements::backups_world::{
    ACTIVE_STANDING, BackupsWorld,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::task_window_file_steps::{
    SENT_CONTENTS, attach_file_through,
};
use crate::support::requirements::task_window_picture_steps::find_file_in_chat;
use crate::support::waiting::wait_for;

const FILES_LIMIT: Duration = Duration::from_secs(60);
const MESSAGE_TEXT: &str = "read this first";

fn send_file_in_chat(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let file_name = captured(captures, 0)?;
    let title = captured(captures, 1)?;
    world.host_unless_hosted()?;
    let task_id = world.save_task(&title)?;
    let host = world.host()?;
    let start = json!({ "command": "start_task", "task_id": task_id });
    let run_id = read_text(&host.run(&start)?, "/id")?;

    let workspace_id = world.workspace_id()?;
    let run_command = |command: &Value| host.run(command);
    let message = attach_file_through(
        &run_command,
        workspace_id,
        MESSAGE_TEXT,
        &file_name,
        SENT_CONTENTS,
    )?;
    host.run(&json!({
        "command": "send_chat_message",
        "workspace_id": workspace_id,
        "run_id": run_id,
        "text": message,
    }))?;
    world.chat_runs.insert(title, run_id);
    Ok(())
}

fn wait_for_same_files(
    world: &BackupsWorld,
    machine_name: &str,
) -> Result<(), String> {
    let host_files = world.host()?.stored_files();
    let expected_files = host_files.list().map_err(describe)?;
    if expected_files.is_empty() {
        return Err("the app server holds no file".to_owned());
    }
    let copied_files = world.machine(machine_name)?.stored_files();
    let description = format!("{machine_name} to hold the same files");
    wait_for(FILES_LIMIT, &description, || {
        let held_files = copied_files.list().map_err(describe)?;
        Ok((held_files == expected_files).then_some(()))
    })
}

fn let_backup_take_over(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    world.start_backup_on(&machine_name)?;
    wait_for_same_files(world, &machine_name)?;
    let host_name = world.host_name()?;
    world.machine_mut(&host_name)?.stop();
    world.wait_for_standing(&machine_name, ACTIVE_STANDING)?;
    world.move_host_to(&machine_name)
}

fn check_file_opens(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let file_name = captured(captures, 0)?;
    let title = captured(captures, 1)?;
    let run_id = world.chat_runs.get(&title).ok_or("no file was sent")?;
    let host = world.host()?;
    let shown =
        host.run(&json!({ "command": "show_run", "run_id": run_id }))?;
    let file = find_file_in_chat(&shown["run"], &file_name)?;

    let workspace_uuid = world.workspace_id()?.parse().map_err(describe)?;
    let contents =
        host.open_attached_file(WorkspaceId(workspace_uuid), file.id)?;
    if contents != SENT_CONTENTS {
        return Err(format!("{file_name} opens as {contents:?}"));
    }
    Ok(())
}

pub const BACKUP_FILE_STEPS: &[StepDefinition<BackupsWorld>] = &[
    StepDefinition {
        pattern: "the user sent the file {string} in the chat of {string}",
        handler: send_file_in_chat,
    },
    StepDefinition {
        pattern: "the backup on {string} takes over",
        handler: let_backup_take_over,
    },
    StepDefinition {
        pattern: "{string} still opens from the chat of {string}",
        handler: check_file_opens,
    },
];
