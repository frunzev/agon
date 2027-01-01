use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::git_origin::run_git;
use crate::support::requirements::fleet_work::release_agent;
use crate::support::requirements::runners_steps::{captured, captured_pair};
use crate::support::requirements::runners_world::RunnersWorld;
use crate::support::requirements::unfinished_work_steps::{
    find_first_start, locate_repository,
};

const COMMITTED_FILES: [&str; 4] =
    ["log", "--all", "--name-only", "--format="];

fn end_work(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let (title, _runner_name) = captured_pair(captures)?;
    let steps = &world.task(&title)?.steps;
    let step = steps.first().cloned().ok_or("the task has no step")?;
    release_agent(world.fleet()?, &step.agent_key)
}

fn check_kept_but_not_committed(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let (hidden_file, title) = captured_pair(captures)?;
    let runner_name = captured(captures, 2)?;
    let start = find_first_start(world, &title, &runner_name)?;
    let repository = locate_repository(&start.folder)?;
    if !repository.join(&hidden_file).exists() {
        return Err(format!("{hidden_file} is gone"));
    }
    let committed = run_git(&repository, &COMMITTED_FILES)?;
    if committed.lines().any(|name| name == hidden_file) {
        return Err(format!("{hidden_file} is in a commit"));
    }
    Ok(())
}

pub const HIDDEN_FILE_COMMIT_STEPS: &[StepDefinition<RunnersWorld>] = &[
    StepDefinition {
        pattern: "the agent of {string} ends its work on {string}",
        handler: end_work,
    },
    StepDefinition {
        pattern: "{string} of {string} on {string} is kept but not committed",
        handler: check_kept_but_not_committed,
    },
];
