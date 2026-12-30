use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::support::git_origin::{LOCAL_REPOSITORY_ADDRESS, run_git};
use crate::support::json_text::read_text;
use crate::support::requirements::approvals_world::ApprovalsWorld;
use crate::support::requirements::push_steps::{
    finish_with_one_commit, wait_for_finished_run,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::task_agents::{
    ASKING_POLICY, describe_project,
};

const READ_ONLY_ACCESS: &str = "read_only";

fn allow_only_reading(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let fleet = world.agents.fleet()?;
    let mut creation = describe_project(fleet, LOCAL_REPOSITORY_ADDRESS);
    creation["repositories"][0]["agent_access"] = json!(READ_ONLY_ACCESS);
    let project = fleet.run(&creation)?;
    world.agents.adopt_project(&project)?;
    world.save_task(&captured(captures, 0)?, ASKING_POLICY)
}

fn finish_task_with_one_commit(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    finish_with_one_commit(world, &captured(captures, 0)?)
}

fn check_nothing_was_pushed(
    world: &mut ApprovalsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let run = wait_for_finished_run(world)?;
    let branch = read_text(&run, "/worktree_branch")?;
    let origin = world
        .agents
        .fleet()?
        .origin_folder(LOCAL_REPOSITORY_ADDRESS);
    let pushed_branches = run_git(&origin, &["branch", "--list", &branch])?;
    if !pushed_branches.is_empty() {
        return Err(format!("the branch {branch} was pushed"));
    }
    Ok(())
}

pub const REPOSITORY_ACCESS_STEPS: &[StepDefinition<ApprovalsWorld>] = &[
    StepDefinition {
        pattern: "agents may only read the repo of {string}",
        handler: allow_only_reading,
    },
    StepDefinition {
        pattern: "the agent of {string} finishes with one commit",
        handler: finish_task_with_one_commit,
    },
    StepDefinition {
        pattern: "nothing is pushed",
        handler: check_nothing_was_pushed,
    },
];
