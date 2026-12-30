use std::collections::BTreeSet;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::support::requirements::agent_runs::{RETRY_COMMAND, STOP_COMMAND};
use crate::support::requirements::approvals_world::{
    ApprovalsWorld, ask_to_push,
};
use crate::support::requirements::client_decision_steps::MAIN_BRANCH;
use crate::support::requirements::push_steps::OWNER_ROLE;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::task_agents::ASKING_POLICY;

const OWNER_COMPUTER: &str = "own-computer";

fn run_on_a_runner(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_asking_agent(&captured(captures, 0)?)
}

fn run_on_a_client(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    world.agents.pair_ready_runner(OWNER_COMPUTER, OWNER_ROLE)?;
    world.save_task(&title, ASKING_POLICY)?;
    world.agents.start_agent_on(&title, OWNER_COMPUTER)
}

fn finish_with_open_request(
    world: &mut ApprovalsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    let approval_id = ask_to_push(&mut world.agents, &title, MAIN_BRANCH)?;
    world.approval_id = Some(approval_id);
    world.agents.order(&title, &json!({ "order": "finish" }))?;
    world.agents.wait_for_run_status(&title, "done")?;
    Ok(())
}

fn approve_on_every_device(
    world: &mut ApprovalsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let approval_id = world.approval_id()?;
    world.approve_everywhere(&approval_id)
}

fn check_decision_refused(
    world: &mut ApprovalsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let approval_id = world.approval_id()?;
    world.check_refused_as_too_late(&approval_id)
}

fn check_nothing_open(
    world: &mut ApprovalsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.check_open_requests(&BTreeSet::new())
}

fn stop_and_start_again(
    world: &mut ApprovalsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    world.agents.change_run(&title, STOP_COMMAND)?;
    world.agents.change_run(&title, RETRY_COMMAND)
}

fn stop_and_write(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    world.agents.change_run(&title, STOP_COMMAND)?;
    world.agents.send_message(&title, &captured(captures, 0)?)
}

fn restart_computer(
    world: &mut ApprovalsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    let computer = world.agents.agent(&title)?.runner_name;
    let fleet = world.agents.fleet()?;
    fleet.runner_mut(&computer)?.kill();
    fleet.restart_machine(&computer)
}

fn ask_as_next_agent(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    let earlier_approval_id = world.approval_id()?;
    world.run_command(&title, &captured(captures, 0)?)?;
    let next_approval_id =
        world.wait_for_request_after(&earlier_approval_id)?;
    world.earlier_approval_id = Some(earlier_approval_id);
    world.approval_id = Some(next_approval_id);
    Ok(())
}

fn check_only_next_open(
    world: &mut ApprovalsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let next_approval_id = world.approval_id()?;
    world.check_open_requests(&BTreeSet::from([next_approval_id]))
}

fn check_earlier_refused(
    world: &mut ApprovalsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let earlier_approval_id = world
        .earlier_approval_id
        .clone()
        .ok_or("no earlier agent asked")?;
    world.approve_everywhere(&earlier_approval_id)?;
    world.check_refused_as_too_late(&earlier_approval_id)
}

pub const ENDED_REQUEST_STEPS: &[StepDefinition<ApprovalsWorld>] = &[
    StepDefinition {
        pattern: "{string} runs on a computer that is only a runner",
        handler: run_on_a_runner,
    },
    StepDefinition {
        pattern: "{string} runs on a computer that is a client and runner",
        handler: run_on_a_client,
    },
    StepDefinition {
        pattern: "its run finished with an approval undecided",
        handler: finish_with_open_request,
    },
    StepDefinition {
        pattern: "the user tries to approve it on every device",
        handler: approve_on_every_device,
    },
    StepDefinition {
        pattern: "the decision is refused",
        handler: check_decision_refused,
    },
    StepDefinition {
        pattern: "no device shows the approval as open",
        handler: check_nothing_open,
    },
    StepDefinition {
        pattern: "the user stops the work and starts it again",
        handler: stop_and_start_again,
    },
    StepDefinition {
        pattern: "the user stops the work and writes {string}",
        handler: stop_and_write,
    },
    StepDefinition {
        pattern: "the computer of the agent stops and starts again",
        handler: restart_computer,
    },
    StepDefinition {
        pattern: "the next agent asks to run {string}",
        handler: ask_as_next_agent,
    },
    StepDefinition {
        pattern: "only the request of the next agent is open",
        handler: check_only_next_open,
    },
    StepDefinition {
        pattern: "the earlier one can no longer be approved",
        handler: check_earlier_refused,
    },
];
