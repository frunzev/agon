use std::fs;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::error_description::describe;
use crate::support::git_origin::{LOCAL_REPOSITORY_ADDRESS, run_git};
use crate::support::requirements::project_files_world::{
    MAIN_BRANCH, ProjectFilesWorld,
};
use crate::support::requirements::project_folder_steps::{
    commit_files, finish_task_on,
};
use crate::support::requirements::runners_steps::captured;

const WORK_FOLDER: &str = "work";
const COMMITTED_TEXT: &str = "committed by a step";

fn fill_repository(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let project_name = captured(captures, 0)?;
    let path = captured(captures, 1)?;
    let fleet = world.fleet()?;
    let origin = fleet.origin_folder(LOCAL_REPOSITORY_ADDRESS);
    let work = fleet.origin_folder(WORK_FOLDER);
    fs::create_dir(&work).map_err(describe)?;
    let origin_text = origin.display().to_string();
    run_git(&work, &["clone", "--quiet", &origin_text, "."])?;
    commit_files(&work, &[(&path, COMMITTED_TEXT)])?;
    run_git(&work, &["push", "--quiet", "origin", MAIN_BRANCH])?;
    world.add_repository_project(&project_name, &work)
}

fn finish_task(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let project = world.project(&captured(captures, 0)?)?;
    finish_task_on(world, &project, &captured(captures, 1)?)
}

fn check_named_hidden(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let expected = format!("{} is a hidden file", captured(captures, 0)?);
    match world.read_answer() {
        Err(refusal) if refusal.contains(&expected) => Ok(()),
        outcome => Err(format!("the opening ended as {outcome:?}")),
    }
}

pub const PROJECT_HIDING_STEPS: &[StepDefinition<ProjectFilesWorld>] = &[
    StepDefinition {
        pattern: "the repository of {string} holds {string}",
        handler: fill_repository,
    },
    StepDefinition {
        pattern: "a task of {string} has run on the runner {string}",
        handler: finish_task,
    },
    StepDefinition {
        pattern: "the app says {string} is a hidden file",
        handler: check_named_hidden,
    },
];
