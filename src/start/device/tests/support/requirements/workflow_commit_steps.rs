use std::fs;
use std::path::PathBuf;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::support::error_description::describe;
use crate::support::git_origin::{LOCAL_REPOSITORY_ADDRESS, run_git};
use crate::support::json_text::read_text;
use crate::support::requirements::agent_starts::{
    read_agent_starts, wait_for_start_under,
};
use crate::support::requirements::asked_workflows::read_step;
use crate::support::requirements::fleet_text::{LOG_OF_RUN, list_texts_in};
use crate::support::requirements::fleet_work::{
    CLAIM_LIMIT, ask_agent_to_report, release_agent, show_run,
    wait_for_step_status,
};
use crate::support::requirements::fleet_workflows::connect_agents;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::task_agents::{
    describe_project, find_repository_folder,
};
use crate::support::requirements::workflow_result_steps::take_placed_agent;
use crate::support::requirements::workflows_world::WorkflowsWorld;
use crate::support::waiting::wait_for;

pub const SENT_BACK: &str = "changes";
pub const ROUND_LIMIT: u32 = 1;
const DONE_STATUS: &str = "done";
const FAILED_STATUS: &str = "failed";
const PUSHED_TEXT: &str = "pushed from the other runner";
const UNPUSHED_COMMIT: &str = "Never pushed";
const MERGE_REQUEST: &str = "Merge origin/";

pub fn use_pushable_project(world: &mut WorkflowsWorld) -> Result<(), String> {
    let fleet = world.fleet()?;
    let project =
        fleet.run(&describe_project(fleet, LOCAL_REPOSITORY_ADDRESS))?;
    fleet.project_id = read_text(&project, "/id")?;
    Ok(())
}

fn allow_sending_work_back(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    use_pushable_project(world)?;
    let later = take_placed_agent(world, &captured(captures, 0)?)?;
    let earlier = take_placed_agent(world, &captured(captures, 1)?)?;
    let workflow_label = captured(captures, 2)?;

    let mut sending_back = connect_agents(&later, &earlier);
    sending_back["condition"] = json!(SENT_BACK);
    sending_back["round_limit"] = json!(ROUND_LIMIT);
    let connections = vec![connect_agents(&earlier, &later), sending_back];
    let agents = vec![earlier, later];
    world.create_signed_workflow(&workflow_label, agents, connections)
}

pub fn finish_first_round(
    world: &mut WorkflowsWorld,
    agent_label: &str,
) -> Result<(), String> {
    let started = world.start_run_of_agent(agent_label)?;
    let fleet = world.fleet()?;
    let step_name = &started.agent.name;
    release_agent(fleet, &started.agent.agent_key)?;
    wait_for_step_status(fleet, &started.run_id, step_name, DONE_STATUS)?;
    Ok(())
}

pub fn wait_for_second_round_end(
    world: &mut WorkflowsWorld,
    agent_label: &str,
) -> Result<(), String> {
    let started = world.find_started_agent(agent_label)?;
    let fleet = world.fleet()?;
    let description = format!("{agent_label} to end its second round");
    wait_for(CLAIM_LIMIT, &description, || {
        let run = show_run(fleet, &started.run_id)?;
        let step = read_step(&run, agent_label)?;
        let earlier_rounds = step["earlier_rounds"].as_array();
        let is_second_round =
            earlier_rounds.is_some_and(|rounds| rounds.len() == 1);
        if is_second_round && step["status"] == FAILED_STATUS {
            return Err(format!("{agent_label} failed in its second round"));
        }
        let is_done = step["status"] == DONE_STATUS;
        Ok((is_second_round && is_done).then_some(()))
    })
}

pub fn find_work_folder(
    world: &mut WorkflowsWorld,
    agent_label: &str,
    runner_name: &str,
) -> Result<PathBuf, String> {
    let agent_key = world.find_started_agent(agent_label)?.agent.agent_key;
    let fleet = world.fleet()?;
    let runner_data = fleet.runner_data_folder(runner_name)?;
    let records = fleet.records_folder();
    let start = wait_for_start_under(records, &agent_key, &runner_data)?;
    let repository_folder = find_repository_folder(&start.folder)?;
    Ok(start.folder.join(repository_folder))
}

pub fn read_pushed_branch(
    world: &mut WorkflowsWorld,
    agent_label: &str,
    reading: &[&str],
) -> Result<String, String> {
    let run_id = world.find_started_agent(agent_label)?.run_id;
    let fleet = world.fleet()?;
    let branch = read_text(&show_run(fleet, &run_id)?, "/worktree_branch")?;
    let origin = fleet.origin_folder(LOCAL_REPOSITORY_ADDRESS);
    let mut reading_branch = reading.to_vec();
    reading_branch.push(&branch);
    run_git(&origin, &reading_branch)
}

fn leave_unpushed_commit(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let agent_label = captured(captures, 0)?;
    let runner_name = captured(captures, 1)?;
    finish_first_round(world, &agent_label)?;
    let folder = find_work_folder(world, &agent_label, &runner_name)?;
    let committing = ["commit", "--allow-empty", "--message", UNPUSHED_COMMIT];
    run_git(&folder, &committing)?;
    Ok(())
}

fn push_and_send_back(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let pusher_label = captured(captures, 0)?;
    let runner_name = captured(captures, 1)?;
    let file_name = captured(captures, 2)?;
    let receiver_label = captured(captures, 3)?;
    finish_first_round(world, &receiver_label)?;
    let folder = find_work_folder(world, &pusher_label, &runner_name)?;
    fs::write(folder.join(&file_name), PUSHED_TEXT).map_err(describe)?;

    send_work_back(world, &pusher_label)?;
    wait_for_second_round_end(world, &receiver_label)
}

pub fn send_work_back(
    world: &mut WorkflowsWorld,
    sender_label: &str,
) -> Result<(), String> {
    let agent_key = world.find_started_agent(sender_label)?.agent.agent_key;
    let fleet = world.fleet()?;
    let outcome_line = format!("OUTCOME: {SENT_BACK}");
    ask_agent_to_report(fleet, &agent_key, &outcome_line)?;
    release_agent(fleet, &agent_key)
}

pub fn check_file_text(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    expected_text: &str,
) -> Result<(), String> {
    let agent_label = captured(captures, 0)?;
    let file_name = captured(captures, 1)?;
    let runner_name = captured(captures, 2)?;
    let folder = find_work_folder(world, &agent_label, &runner_name)?;
    let found_text =
        fs::read_to_string(folder.join(&file_name)).map_err(describe)?;
    if found_text != expected_text {
        return Err(format!("{file_name} holds {found_text:?}"));
    }
    Ok(())
}

fn check_finds_file(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    check_file_text(world, captures, PUSHED_TEXT)
}

pub fn check_told(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    request: &str,
) -> Result<(), String> {
    let agent_label = captured(captures, 0)?;
    let agent_key = world.find_started_agent(&agent_label)?.agent.agent_key;
    let records = world.fleet()?.records_folder();
    let is_told = read_agent_starts(records, &agent_key)?
        .iter()
        .any(|start| start.prompt.contains(request));
    if !is_told {
        return Err(format!("{agent_label} was never told {request:?}"));
    }
    Ok(())
}

fn check_told_to_merge(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    check_told(world, captures, MERGE_REQUEST)
}

fn check_commit_pushed(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let agent_label = captured(captures, 0)?;
    let listing = ["log", "--format=%s"];
    let subjects = read_pushed_branch(world, &agent_label, &listing)?;
    if !subjects.lines().any(|subject| subject == UNPUSHED_COMMIT) {
        return Err(format!("the pushed branch has only {subjects:?}"));
    }
    Ok(())
}

fn check_log_says(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let run_id = world.find_started_agent(&captured(captures, 0)?)?.run_id;
    let expected_text = captured(captures, 1)?;
    let run = show_run(world.fleet()?, &run_id)?;
    let log_texts = list_texts_in(&run, LOG_OF_RUN);
    if !log_texts.iter().any(|text| text.contains(&expected_text)) {
        return Err(format!("{expected_text:?} is not in {log_texts:?}"));
    }
    Ok(())
}

pub const COMMIT_STEPS: &[StepDefinition<WorkflowsWorld>] = &[
    StepDefinition {
        pattern: "{string} may send the work back to {string} in the \
                  workflow {string}",
        handler: allow_sending_work_back,
    },
    StepDefinition {
        pattern: "{string} has a commit on {string} that was never pushed",
        handler: leave_unpushed_commit,
    },
    StepDefinition {
        pattern: "{string} on {string} pushes the file {string} and sends \
                  the work back to {string}",
        handler: push_and_send_back,
    },
    StepDefinition {
        pattern: "{string} finds the file {string} on {string}",
        handler: check_finds_file,
    },
    StepDefinition {
        pattern: "{string} is told to merge the pushed commits first",
        handler: check_told_to_merge,
    },
    StepDefinition {
        pattern: "the pushed branch has the commit of {string}",
        handler: check_commit_pushed,
    },
    StepDefinition {
        pattern: "the log of {string} says {string}",
        handler: check_log_says,
    },
];
