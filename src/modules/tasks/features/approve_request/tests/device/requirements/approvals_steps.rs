use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::{
    StepDefinition, run_tagged_scenarios,
};
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use super::approval_setting_steps::APPROVAL_SETTING_STEPS;
use super::approved_commit_steps::APPROVED_COMMIT_STEPS;
use super::changed_request_steps::CHANGED_REQUEST_STEPS;
use super::ended_request_steps::ENDED_REQUEST_STEPS;
use super::open_branch_steps::OPEN_BRANCH_STEPS;
use crate::support::error_description::describe;
use crate::support::requirements::approvals_world::{
    APPROVED, ApprovalsWorld, DENIED,
};
use crate::support::requirements::asking_agent_steps::ASKING_AGENT_STEPS;
pub use crate::support::requirements::bound_features::APPROVALS_FEATURE;
use crate::support::requirements::bound_features::{
    RUNNER_TAG, SERVER_TAG, load_bound_rules,
};
use crate::support::requirements::client_decision_steps::CLIENT_DECISION_STEPS;
use crate::support::requirements::machine_communication_steps::join_step_tables;
use crate::support::requirements::outside_client_steps::OUTSIDE_CLIENT_STEPS;
use crate::support::requirements::push_steps::PUSH_STEPS;
use crate::support::requirements::repository_access_steps::REPOSITORY_ACCESS_STEPS;
use crate::support::requirements::runners_steps::captured;
use crate::support::shown_approvals::decide_as_shown;

fn wait_to_run_command(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    world.start_asking_agent(&title)?;
    world.run_command(&title, &captured(captures, 1)?)?;
    world.approval_id = Some(world.agents.wait_for_approval_of(&title)?);
    Ok(())
}

fn decide_as_user(
    world: &mut ApprovalsWorld,
    decision: &str,
) -> Result<(), String> {
    let approval_id = world.approval_id()?;
    let fleet = world.agents.fleet()?;
    decide_as_shown(|command| fleet.run(command), &approval_id, decision)?;
    Ok(())
}

fn approve(
    world: &mut ApprovalsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    decide_as_user(world, APPROVED)
}

fn deny(
    world: &mut ApprovalsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    decide_as_user(world, DENIED)
}

pub fn check_command_ran(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    world.wait_until_command_ran(&title, &captured(captures, 0)?)
}

fn check_agent_was_told(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    let expected = json!({ "denied": captured(captures, 0)? });
    world.agents.wait_until_heard(&title, &expected)
}

fn check_goes_on_working(
    world: &mut ApprovalsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    world.agents.check_goes_on_working(&title)
}

fn check_command_did_not_run(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    world.agents.check_goes_on_working(&title)?;
    let command = captured(captures, 0)?;
    if !world.holds_target_folder(&title, &command)? {
        return Err(format!("{command} ran without permission"));
    }
    Ok(())
}

const DECISION_STEPS: &[StepDefinition<ApprovalsWorld>] = &[
    StepDefinition {
        pattern: "the agent of {string} waits to run {string}",
        handler: wait_to_run_command,
    },
    StepDefinition {
        pattern: "the user approves it",
        handler: approve,
    },
    StepDefinition {
        pattern: "the user denies it",
        handler: deny,
    },
    StepDefinition {
        pattern: "the agent runs {string}",
        handler: check_command_ran,
    },
    StepDefinition {
        pattern: "the agent is told {string}",
        handler: check_agent_was_told,
    },
    StepDefinition {
        pattern: "the agent keeps working",
        handler: check_goes_on_working,
    },
    StepDefinition {
        pattern: "{string} does not run",
        handler: check_command_did_not_run,
    },
];

pub fn list_approval_steps() -> Vec<StepDefinition<ApprovalsWorld>> {
    join_step_tables(&[
        DECISION_STEPS,
        CHANGED_REQUEST_STEPS,
        CLIENT_DECISION_STEPS,
        ENDED_REQUEST_STEPS,
        OUTSIDE_CLIENT_STEPS,
        APPROVAL_SETTING_STEPS,
        ASKING_AGENT_STEPS,
        PUSH_STEPS,
        REPOSITORY_ACCESS_STEPS,
        APPROVED_COMMIT_STEPS,
        OPEN_BRANCH_STEPS,
    ])
}

fn run_approval_scenarios(tag: &str) -> Result<(), String> {
    let feature = load_bound_rules(APPROVALS_FEATURE)?;
    let steps = list_approval_steps();
    run_tagged_scenarios(&feature, tag, &steps, ApprovalsWorld::default)
        .map_err(describe)
}

#[test]
fn approvals_server_scenarios_pass() -> Result<(), String> {
    run_approval_scenarios(SERVER_TAG)
}

#[test]
fn approvals_runner_scenarios_pass() -> Result<(), String> {
    run_approval_scenarios(RUNNER_TAG)
}
