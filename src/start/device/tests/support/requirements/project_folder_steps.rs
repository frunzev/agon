use std::fs;
use std::path::Path;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::error_description::describe;
use crate::support::git_origin::run_git;
use crate::support::requirements::fleet_work::{
    release_agent, wait_for_step_status,
};
use crate::support::requirements::link_steps::require_name;
use crate::support::requirements::project_files_world::{
    FolderProject, MAIN_BRANCH, ProjectFilesWorld,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::watched_runs::{
    plan_watched_step, start_run_on,
};

pub const THIS_COMPUTER_NAME: &str = "this-computer";
pub const FOLDER_FILE_NAMES: [&str; 2] = ["src", "README.md"];
pub const COPY_OWNER_NAME: &str = "office-pc";
const COPY_FOLDER_PARENT: &str = "~/projects";
const SEED_FILES: [(&str, &str); 2] =
    [("README.md", "hello"), ("src/main.rs", "fn main() {}")];
const PLACED_FILE_TEXT: &str = "placed by a step";
const REPOSITORY_CACHE_FOLDER: &str = "repository-cache";
const TASK_TITLE: &str = "Earlier work";

pub fn start_folder_repository(root: &Path) -> Result<(), String> {
    fs::create_dir_all(root).map_err(describe)?;
    let initial_branch = format!("--initial-branch={MAIN_BRANCH}");
    run_git(root, &["init", "--quiet", &initial_branch])?;
    commit_files(root, &SEED_FILES)
}

pub fn commit_files(
    root: &Path,
    files: &[(&str, &str)],
) -> Result<(), String> {
    for (path, text) in files {
        let file = root.join(path);
        let parent = file.parent().ok_or("a file needs a folder")?;
        fs::create_dir_all(parent).map_err(describe)?;
        fs::write(file, text).map_err(describe)?;
    }
    run_git(root, &["add", "--all"])?;
    run_git(root, &["commit", "--quiet", "--message", "Change"])?;
    Ok(())
}

fn commit_on_branch(
    root: &Path,
    branch: &str,
    file: (&str, &str),
) -> Result<(), String> {
    if branch != MAIN_BRANCH {
        run_git(root, &["switch", "--quiet", "--create", branch])?;
    }
    commit_files(root, &[file])?;
    run_git(root, &["switch", "--quiet", MAIN_BRANCH])?;
    Ok(())
}

fn add_project_folder(
    world: &mut ProjectFilesWorld,
    name: &str,
    home_path: &str,
    owner: &str,
) -> Result<(), String> {
    let root = world.place_home_path(owner, home_path)?;
    start_folder_repository(&root)?;
    world.add_folder_project(name, owner, &root)
}

pub fn add_copy_on(
    world: &mut ProjectFilesWorld,
    name: &str,
    owner: &str,
) -> Result<(), String> {
    let home_path = format!("{COPY_FOLDER_PARENT}/{name}");
    add_project_folder(world, name, &home_path, owner)
}

fn add_captured_folder(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    owner: &str,
) -> Result<(), String> {
    let name = captured(captures, 0)?;
    let home_path = captured(captures, 1)?;
    add_project_folder(world, &name, &home_path, owner)
}

fn place_folder_on_this_computer(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    add_captured_folder(world, captures, THIS_COMPUTER_NAME)
}

fn place_folder_on_named_computer(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    add_captured_folder(world, captures, &captured(captures, 2)?)
}

fn place_copy_on_runner(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    add_copy_on(world, &captured(captures, 0)?, &captured(captures, 1)?)
}

fn place_project_in_workspace(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    require_name(
        &captured(captures, 1)?,
        crate::support::requirements::fleet::WORKSPACE_NAME,
    )?;
    add_copy_on(world, &captured(captures, 0)?, COPY_OWNER_NAME)
}

fn check_no_task_has_run(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let project = world.project(&captured(captures, 0)?)?;
    let owner_data = world.fleet()?.runner_data_folder(&project.owner)?;
    let Ok(mut clones) =
        fs::read_dir(owner_data.join(REPOSITORY_CACHE_FOLDER))
    else {
        return Ok(());
    };
    if clones.next().is_some() {
        return Err("a task has already cloned the folder".to_owned());
    }
    Ok(())
}

pub fn finish_task_on(
    world: &mut ProjectFilesWorld,
    project: &FolderProject,
    runner_name: &str,
) -> Result<(), String> {
    let fleet = world.fleet()?;
    fleet.project_id.clone_from(&project.project_id);
    let step = plan_watched_step();
    let started = start_run_on(fleet, runner_name, TASK_TITLE, step)?;
    release_agent(fleet, &started.step.agent_key)?;
    let step_name = &started.step.name;
    wait_for_step_status(fleet, &started.run_id, step_name, "done")?;
    Ok(())
}

fn commit_after_the_last_task(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let project = world.project(&world.last_project_name()?)?;
    finish_task_on(world, &project, &project.owner)?;
    let added_file = captured(captures, 0)?;
    commit_files(&project.root, &[(&added_file, PLACED_FILE_TEXT)])
}

fn place_folder_entries(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let project = world.project(&world.last_project_name()?)?;
    let folder = captured(captures, 0)?;
    let inner_folder = captured(captures, 1)?;
    let inner_file = format!("{folder}/{inner_folder}/inner.txt");
    let direct_file = format!("{folder}/{}", captured(captures, 2)?);
    let files = [
        (inner_file.as_str(), PLACED_FILE_TEXT),
        (direct_file.as_str(), PLACED_FILE_TEXT),
    ];
    commit_files(&project.root, &files)
}

fn check_file_text_is_placed(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let project = world.project(&world.last_project_name()?)?;
    let file = project.root.join(captured(captures, 0)?);
    let placed_text = fs::read_to_string(file).map_err(describe)?;
    require_name(&placed_text, &captured(captures, 1)?)
}

fn write_file_on_branch(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let path = captured(captures, 0)?;
    let name = captured(captures, 1)?;
    if !world.has_project(&name) {
        add_copy_on(world, &name, COPY_OWNER_NAME)?;
    }
    let root = world.project(&name)?.root;
    let text = captured(captures, 2)?;
    commit_on_branch(&root, &captured(captures, 3)?, (&path, &text))?;
    world.last_file = Some(path);
    Ok(())
}

fn write_same_file_on_branch(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let root = world.project(&world.last_project_name()?)?.root;
    let path = world.last_file.clone().ok_or("no file was written")?;
    let text = captured(captures, 0)?;
    commit_on_branch(&root, &captured(captures, 1)?, (&path, &text))
}

pub const PROJECT_FOLDER_STEPS: &[StepDefinition<ProjectFilesWorld>] = &[
    StepDefinition {
        pattern: "the project {string} is the folder {string} of this \
                  computer",
        handler: place_folder_on_this_computer,
    },
    StepDefinition {
        pattern: "the project {string} is the folder {string} of {string}",
        handler: place_folder_on_named_computer,
    },
    StepDefinition {
        pattern: "the project {string} has a copy on the runner {string}",
        handler: place_copy_on_runner,
    },
    StepDefinition {
        pattern: "the project {string} is in the workspace {string}",
        handler: place_project_in_workspace,
    },
    StepDefinition {
        pattern: "no task of {string} has run yet",
        handler: check_no_task_has_run,
    },
    StepDefinition {
        pattern: "its folder got a commit that adds {string} after the \
                  last task",
        handler: commit_after_the_last_task,
    },
    StepDefinition {
        pattern: "its folder {string} holds the folder {string} and the \
                  file {string}",
        handler: place_folder_entries,
    },
    StepDefinition {
        pattern: "its file {string} holds {string}",
        handler: check_file_text_is_placed,
    },
    StepDefinition {
        pattern: "the file {string} of {string} says {string} on the \
                  branch {string}",
        handler: write_file_on_branch,
    },
    StepDefinition {
        pattern: "it says {string} on the branch {string}",
        handler: write_same_file_on_branch,
    },
];
