use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::error_description::describe;
use crate::support::requirements::agent_starts::{
    AgentStart, wait_for_start_under,
};
use crate::support::requirements::fleet_work::{
    CHANGE_REQUEST_FILE_NAME, CLAIM_LIMIT, COMMIT_REQUEST_FILE_NAME,
    let_agent_change_file,
};
use crate::support::requirements::runners_steps::{captured, captured_pair};
use crate::support::requirements::runners_world::RunnersWorld;
use crate::support::requirements::task_agents::find_repository_folder;
use crate::support::requirements::unfinished_work_checks::{
    check_agent_started_with_change, is_in_log, wait_for_saved_unfinished_work,
};
use crate::support::waiting::wait_for;

const CHANGED_TEXT_PREFIX: &str = "work of the agent on ";
const OWN_VERSION_PREFIX: &str = "own version on ";
const KEPT_FILE_EXTENSION: &str = "patch";
const LATIN_TEXT_REQUEST: &str = "caf\\0351";
const LATIN_TEXT: &[u8] = b"caf\xe9\n";
const LOCKED_FILE_NAME: &str = "locked.txt";
const NO_ACCESS: u32 = 0o000;

fn change_file_in_task(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    request_file_name: &str,
    changed_text: &str,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let changed_path = captured(captures, 1)?;
    let title = captured(captures, 2)?;
    let step = world.start_task_on(&runner_name, &title)?;

    let change = (changed_path.as_str(), changed_text);
    let run_id = world.run_id(&title)?;
    let fleet = world.fleet()?;
    let_agent_change_file(fleet, &step.agent_key, request_file_name, change)?;
    wait_for_saved_unfinished_work(fleet, &run_id, &step.name)?;
    world.changed_file = Some((changed_path, changed_text.to_owned()));
    Ok(())
}

fn describe_agent_text(captures: &StepCaptures) -> Result<String, String> {
    Ok(format!("{CHANGED_TEXT_PREFIX}{}", captured(captures, 0)?))
}

fn agent_changed_file(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let text = describe_agent_text(captures)?;
    change_file_in_task(world, captures, CHANGE_REQUEST_FILE_NAME, &text)
}

fn agent_committed_file(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let text = describe_agent_text(captures)?;
    change_file_in_task(world, captures, COMMIT_REQUEST_FILE_NAME, &text)
}

fn agent_wrote_latin_text(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let request_file_name = CHANGE_REQUEST_FILE_NAME;
    change_file_in_task(world, captures, request_file_name, LATIN_TEXT_REQUEST)
}

fn find_continued_start(
    world: &mut RunnersWorld,
) -> Result<AgentStart, String> {
    let (runner_name, step) = world
        .continued_step
        .clone()
        .ok_or("no agent continued the task")?;
    let fleet = world.fleet()?;
    let runner_data = fleet.runner_data_folder(&runner_name)?;
    wait_for_start_under(fleet.records_folder(), &step.agent_key, &runner_data)
}

fn agent_starts_with_change(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let changed_path = captured(captures, 0)?;
    let start = find_continued_start(world)?;
    let (_path, changed_text) = world
        .changed_file
        .as_ref()
        .ok_or("no agent changed a file")?;
    check_agent_started_with_change(&start, (&changed_path, changed_text))
}

fn agent_starts_with_latin_text(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let changed_path = captured(captures, 0)?;
    let start = find_continued_start(world)?;
    let changed_file = locate_repository(&start.folder)?.join(&changed_path);
    let found_bytes = fs::read(changed_file).map_err(describe)?;
    if found_bytes != LATIN_TEXT {
        return Err(format!("{changed_path} became {found_bytes:?}"));
    }
    Ok(())
}

fn describe_own_version(runner_name: &str) -> String {
    format!("{OWN_VERSION_PREFIX}{runner_name}\n")
}

pub fn locate_repository(task_folder: &Path) -> Result<PathBuf, String> {
    Ok(task_folder.join(find_repository_folder(task_folder)?))
}

pub fn find_first_start(
    world: &mut RunnersWorld,
    title: &str,
    runner_name: &str,
) -> Result<AgentStart, String> {
    let steps = &world.task(title)?.steps;
    let first_step = steps.first().cloned().ok_or("the task has no step")?;
    let fleet = world.fleet()?;
    let runner_data = fleet.runner_data_folder(runner_name)?;
    let records = fleet.records_folder();
    wait_for_start_under(records, &first_step.agent_key, &runner_data)
}

fn runner_has_another_version(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let (runner_name, changed_path) = captured_pair(captures)?;
    let title = captured(captures, 2)?;
    let first_start = find_first_start(world, &title, &runner_name)?;

    let repository = locate_repository(&first_start.folder)?;
    let own_file = repository.join(&changed_path);
    let own_folder = own_file.parent().ok_or("the file has no folder")?;
    fs::create_dir_all(own_folder).map_err(describe)?;
    fs::write(&own_file, describe_own_version(&runner_name)).map_err(describe)
}

fn find_kept_file(task_folder: &Path) -> Result<PathBuf, String> {
    for entry in fs::read_dir(task_folder).map_err(describe)? {
        let path = entry.map_err(describe)?.path();
        let extension = path.extension().unwrap_or_default();
        if extension == KEPT_FILE_EXTENSION {
            return Ok(path);
        }
    }
    Err(format!("no file was kept in {}", task_folder.display()))
}

fn runner_keeps_both_versions(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let (runner_name, changed_path) = captured_pair(captures)?;
    let start = find_continued_start(world)?;
    let own_file = locate_repository(&start.folder)?.join(&changed_path);
    let own_text = fs::read_to_string(own_file).map_err(describe)?;
    if own_text != describe_own_version(&runner_name) {
        return Err(format!("{changed_path} became {own_text:?}"));
    }

    let (_path, saved_text) = world
        .changed_file
        .as_ref()
        .ok_or("no agent changed a file")?;
    let kept_file = find_kept_file(&start.folder)?;
    let kept_text = fs::read_to_string(kept_file).map_err(describe)?;
    if !kept_text.contains(saved_text) {
        return Err(format!("the kept file holds only {kept_text:?}"));
    }
    Ok(())
}

fn kept_file_is_named(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let run_id = world.run_id(&captured(captures, 0)?)?;
    let start = find_continued_start(world)?;
    let kept_file = find_kept_file(&start.folder)?;
    let file_name = kept_file.file_name().unwrap_or_default();
    let file_name = file_name.to_string_lossy();
    if !start.prompt.contains(&*file_name) {
        return Err(format!("the agent was not told of {file_name}"));
    }

    if !is_in_log(world.fleet()?, &run_id, &file_name)? {
        return Err(format!("the log does not name {file_name}"));
    }
    Ok(())
}

fn nobody_can_read_a_file(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    let runner_name = captured(captures, 1)?;
    let start = find_first_start(world, &title, &runner_name)?;
    let locked_file = locate_repository(&start.folder)?.join(LOCKED_FILE_NAME);
    fs::write(&locked_file, LATIN_TEXT).map_err(describe)?;
    let no_access = Permissions::from_mode(NO_ACCESS);
    fs::set_permissions(&locked_file, no_access).map_err(describe)
}

fn log_says(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let run_id = world.run_id(&captured(captures, 0)?)?;
    let expected_text = captured(captures, 1)?;
    let description = format!("the log to say {expected_text}");
    let fleet = world.fleet()?;
    wait_for(CLAIM_LIMIT, &description, || {
        let is_said = is_in_log(fleet, &run_id, &expected_text)?;
        Ok(is_said.then_some(()))
    })
}

pub const UNFINISHED_WORK_STEPS: &[StepDefinition<RunnersWorld>] = &[
    StepDefinition {
        pattern: "the agent on {string} changed {string} in {string}",
        handler: agent_changed_file,
    },
    StepDefinition {
        pattern: "the agent on {string} committed {string} in {string}",
        handler: agent_committed_file,
    },
    StepDefinition {
        pattern: "the agent on {string} wrote Latin-1 to {string} in {string}",
        handler: agent_wrote_latin_text,
    },
    StepDefinition {
        pattern: "it starts with the change to {string}",
        handler: agent_starts_with_change,
    },
    StepDefinition {
        pattern: "it starts with the same Latin-1 text in {string}",
        handler: agent_starts_with_latin_text,
    },
    StepDefinition {
        pattern: "{string} has another version of {string} in {string}",
        handler: runner_has_another_version,
    },
    StepDefinition {
        pattern: "{string} keeps both versions of {string}",
        handler: runner_keeps_both_versions,
    },
    StepDefinition {
        pattern: "the agent and the log of {string} name the file that was \
                  kept",
        handler: kept_file_is_named,
    },
    StepDefinition {
        pattern: "nobody can read a file of {string} on {string}",
        handler: nobody_can_read_a_file,
    },
    StepDefinition {
        pattern: "the log of {string} says {string}",
        handler: log_says,
    },
];
