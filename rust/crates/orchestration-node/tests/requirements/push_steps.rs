use std::fs;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::approvals_world::{APPROVED, ApprovalsWorld, describe_decision};
use crate::fleet_text::{describe, read_text};
use crate::git_origin::{LOCAL_REPOSITORY_ADDRESS, run_git};
use crate::project_folder_steps::start_folder_repository;
use crate::runners_steps::captured;
use crate::task_agents::{
    ASKING_POLICY, RUNNER_ROLE, describe_project, find_repository_folder,
};

const FOLDER_OPENING: &str = "a folder ~/";
const FOLDER_CLOSING: &str = " on this computer";
const HOME_PREFIX: &str = "~/";
const FOLDER_OWNER: &str = "office-pc";
const OWNER_ROLE: &str = "client_and_runner";
const DEVICE_SEPARATOR: char = ':';
const DEVICE_PARTS: usize = 3;
const CHANGED_FILE: &str = "notes.txt";

pub fn change_a_file_and_finish(
    world: &mut ApprovalsWorld,
    title: &str,
) -> Result<(), String> {
    let folder = world.agents.agent(title)?.folder;
    let repository_folder = find_repository_folder(&folder)?;
    let path = format!("{repository_folder}/{CHANGED_FILE}");
    let write = json!({ "order": "write_file", "path": path, "text": "new" });
    world.agents.order(title, &write)?;
    world.agents.order(title, &json!({ "order": "finish" }))
}

pub fn finish_with_one_commit(
    world: &mut ApprovalsWorld,
    title: &str,
) -> Result<(), String> {
    world.agents.start_agent(title)?;
    change_a_file_and_finish(world, title)
}

pub fn wait_for_finished_run(
    world: &mut ApprovalsWorld,
) -> Result<Value, String> {
    let title = world.last_title()?;
    world.agents.wait_for_run_status(&title, "done")
}

fn read_branch(run: &Value, named_branch: &str) -> Result<String, String> {
    let branch = read_text(run, "/worktree_branch")?;
    if !branch.contains(named_branch) {
        return Err(format!("the branch {branch} is not {named_branch}"));
    }
    Ok(branch)
}

fn name_task_branch(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
) -> Result<String, String> {
    world.named_branch = Some(captured(captures, 0)?);
    world.last_title()
}

fn push_by_itself(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = name_task_branch(world, captures)?;
    finish_with_one_commit(world, &title)
}

fn check_push_happened(
    world: &mut ApprovalsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let run = wait_for_finished_run(world)?;
    let named_branch = world.named_branch.clone().ok_or("nothing pushed")?;
    let branch = read_branch(&run, &named_branch)?;
    let origin = world
        .agents
        .fleet()?
        .origin_folder(LOCAL_REPOSITORY_ADDRESS);
    let pushed_file = format!("{branch}:{CHANGED_FILE}");
    run_git(&origin, &["cat-file", "-e", &pushed_file])?;
    Ok(())
}

fn use_hosted_repository(
    world: &mut ApprovalsWorld,
    address: &str,
) -> Result<(), String> {
    let fleet = world.agents.fleet()?;
    let origin = fleet.origin_folder(LOCAL_REPOSITORY_ADDRESS);
    let copy = fleet.origin_folder(address);
    let parent = copy.parent().ok_or("the address has no folder")?;
    fs::create_dir_all(parent).map_err(describe)?;
    let copy_text = copy.display().to_string();
    run_git(&origin, &["clone", "--quiet", "--bare", ".", &copy_text])?;
    world.agents.use_repository(address)?;
    world.agents.pair_ready_runner(FOLDER_OWNER, RUNNER_ROLE)?;
    world.push_place = Some(address.to_owned());
    Ok(())
}

fn use_folder_repository(
    world: &mut ApprovalsWorld,
    path_in_home: &str,
) -> Result<(), String> {
    world.agents.pair_ready_runner(FOLDER_OWNER, OWNER_ROLE)?;
    let fleet = world.agents.fleet()?;
    let root = fleet.runner(FOLDER_OWNER)?.home.path().join(path_in_home);
    start_folder_repository(&root)?;
    let checked = fleet.run_on_machine(
        FOLDER_OWNER,
        &json!({ "command": "check_local_folder", "path": root }),
    )?;
    let address = read_text(&checked, "/address")?;
    let create = describe_project(fleet, &address);
    let project = fleet.run_on_machine(FOLDER_OWNER, &create)?;
    world.agents.adopt_project(&project)?;

    let mut address_parts = address.splitn(DEVICE_PARTS, DEVICE_SEPARATOR);
    let folder = address_parts.nth(DEVICE_PARTS - 1);
    let folder = folder.ok_or("the address names no folder")?;
    if !folder.ends_with(path_in_home) {
        return Err(format!("the project uses the folder {folder}"));
    }
    world.push_place = Some(format!("{folder}{FOLDER_CLOSING}"));
    Ok(())
}

fn place_task_in_repository(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    let repository = captured(captures, 1)?;
    match repository.strip_prefix(FOLDER_OPENING) {
        Some(path_in_home) => use_folder_repository(world, path_in_home)?,
        None => use_hosted_repository(world, &repository)?,
    }
    world.save_task(&title, ASKING_POLICY)
}

fn approve_push_of_one_commit(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = name_task_branch(world, captures)?;
    world.agents.start_agent_on(&title, FOLDER_OWNER)?;
    change_a_file_and_finish(world, &title)?;
    let approval_id = world.wait_for_approval_of(&title)?;
    let approval = describe_decision(&approval_id, APPROVED);
    world.agents.fleet()?.run(&approval)?;
    Ok(())
}

fn shorten_place(place: &str, shown_place: &str) -> String {
    let Some(path_in_home) = shown_place.strip_prefix(HOME_PREFIX) else {
        return place.to_owned();
    };
    match place.strip_suffix(path_in_home) {
        Some(_home) => shown_place.to_owned(),
        None => place.to_owned(),
    }
}

fn check_task_says(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let expected_text = captured(captures, 0)?;
    let run = wait_for_finished_run(world)?;
    let named_branch = world.named_branch.clone().ok_or("nothing pushed")?;
    let branch = read_branch(&run, &named_branch)?;
    let place = world.push_place.clone().ok_or("no place to push to")?;
    let (_, shown_place) = expected_text
        .rsplit_once(" in ")
        .ok_or("the text names no place")?;
    if shorten_place(&place, shown_place) != shown_place {
        return Err(format!("the commit went to {place}"));
    }

    let expected_line = expected_text
        .replace(&named_branch, &branch)
        .replace(shown_place, &place);
    let log_lines = run["log"].as_array().cloned().unwrap_or_default();
    let is_said = log_lines.iter().any(|line| line["text"] == expected_line);
    if !is_said {
        return Err(format!("{expected_line:?} is not in {log_lines:?}"));
    }
    Ok(())
}

pub const PUSH_STEPS: &[StepDefinition<ApprovalsWorld>] = &[
    StepDefinition {
        pattern: "its agent pushes to {string}",
        handler: push_by_itself,
    },
    StepDefinition {
        pattern: "the push happens",
        handler: check_push_happened,
    },
    StepDefinition {
        pattern: "the task {string} works in {string}",
        handler: place_task_in_repository,
    },
    StepDefinition {
        pattern: "the push of its one commit to {string} is approved",
        handler: approve_push_of_one_commit,
    },
    StepDefinition {
        pattern: "the task says {string}",
        handler: check_task_says,
    },
];
