use std::fs;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::error_description::describe;
use crate::support::requirements::asked_workflows::read_step;
use crate::support::requirements::fleet_work::{
    CLAIM_LIMIT, CLAUDE_CODE_KIND, release_agent, show_run,
};
use crate::support::requirements::runners_steps::{captured, captured_pair};
use crate::support::requirements::workflow_agent_placing::{
    pair_and_target, wait_for_agent_on_runner,
};
use crate::support::requirements::workflow_commit_steps::{
    check_file_text, find_work_folder, read_pushed_branch,
    use_pushable_project,
};
use crate::support::requirements::workflows_world::WorkflowsWorld;
use crate::support::waiting::wait_for;

const RUNNING_STATUS: &str = "running";

pub fn describe_work(agent_label: &str) -> String {
    format!("work of {agent_label}")
}

fn work_at_the_same_time(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let mut agents = Vec::new();
    for position in [0, 2] {
        let agent_label = captured(captures, position)?;
        let runner_name = captured(captures, position + 1)?;
        let runs_on = pair_and_target(world, &runner_name)?;
        agents.push(world.plan_agent(&agent_label, CLAUDE_CODE_KIND, runs_on));
    }
    let workflow_label = captured(captures, 4)?;
    use_pushable_project(world)?;
    world.create_signed_workflow(&workflow_label, agents, Vec::new())?;

    world.start_run(&workflow_label)?;
    for position in [0, 2] {
        let agent_label = captured(captures, position)?;
        let runner_name = captured(captures, position + 1)?;
        wait_for_agent_on_runner(world, &agent_label, &runner_name)?;
    }
    Ok(())
}

fn finish_with_file(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let (agent_label, runner_name) = captured_pair(captures)?;
    let file_name = captured(captures, 2)?;
    let folder = find_work_folder(world, &agent_label, &runner_name)?;
    let file_text = describe_work(&agent_label);
    fs::write(folder.join(&file_name), file_text).map_err(describe)?;

    let started = world.find_started_agent(&agent_label)?;
    let fleet = world.fleet()?;
    release_agent(fleet, &started.agent.agent_key)?;
    let description = format!("{agent_label} to end");
    wait_for(CLAIM_LIMIT, &description, || {
        let run = show_run(fleet, &started.run_id)?;
        let step = read_step(&run, &agent_label)?;
        Ok((step["status"] != RUNNING_STATUS).then_some(()))
    })
}

fn check_branch_has_files(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let agent_label = captured(captures, 0)?;
    let listing = ["ls-tree", "--name-only"];
    let pushed_files = read_pushed_branch(world, &agent_label, &listing)?;
    for position in [1, 2] {
        let file_name = captured(captures, position)?;
        if !pushed_files.lines().any(|name| name == file_name) {
            return Err(format!("{file_name} is not in {pushed_files:?}"));
        }
    }
    Ok(())
}

fn check_keeps_file(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let expected_text = describe_work(&captured(captures, 0)?);
    check_file_text(world, captures, &expected_text)
}

pub const PUSH_STEPS: &[StepDefinition<WorkflowsWorld>] = &[
    StepDefinition {
        pattern: "{string} on {string} and {string} on {string} work at \
                  the same time in the workflow {string}",
        handler: work_at_the_same_time,
    },
    StepDefinition {
        pattern: "{string} on {string} finishes with the file {string}",
        handler: finish_with_file,
    },
    StepDefinition {
        pattern: "the pushed branch of {string} has the files {string} and \
                  {string}",
        handler: check_branch_has_files,
    },
    StepDefinition {
        pattern: "{string} still has the file {string} on {string}",
        handler: check_keeps_file,
    },
];
