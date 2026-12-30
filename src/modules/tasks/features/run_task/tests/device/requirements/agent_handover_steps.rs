use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::run_task::device::requirements::late_message_steps::finish_task;
use crate::support::requirements::agent_choice_names::find_agent_program;
use crate::support::requirements::agent_starts::{
    AgentStart, read_agent_starts,
};
use crate::support::requirements::fleet_work::CLAIM_LIMIT;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::task_window_world::TaskWindowWorld;
use crate::support::waiting::wait_for;

const STARTS_AFTER_HANDOVER: usize = 2;
const FIRST_PROGRAM: &str = "claude";

fn finish_the_work(
    world: &mut TaskWindowWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    finish_task(world, &title)
}

fn write_to_another_agent(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let agent = find_agent_program(&captured(captures, 0)?)?;
    let title = world.last_title()?;
    let run_id = world.agents.run_id(&title)?;
    let fleet = world.agents.fleet()?;
    fleet.run(&json!({
        "command": "send_chat_message",
        "workspace_id": fleet.workspace_id,
        "run_id": run_id,
        "text": captured(captures, 1)?,
        "choice": { "agent": agent.kind },
    }))?;
    Ok(())
}

fn wait_for_both_starts(
    world: &mut TaskWindowWorld,
) -> Result<Vec<AgentStart>, String> {
    let title = world.last_title()?;
    let agent_key = world.agents.agent(&title)?.key;
    let fleet = world.agents.fleet()?;
    wait_for(CLAIM_LIMIT, "the second agent to start", || {
        let starts = read_agent_starts(fleet.records_folder(), &agent_key)?;
        Ok((starts.len() == STARTS_AFTER_HANDOVER).then_some(starts))
    })
}

fn check_second_start(
    world: &mut TaskWindowWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    wait_for_both_starts(world)?;
    Ok(())
}

fn find_start_of_new_agent(
    world: &mut TaskWindowWorld,
) -> Result<AgentStart, String> {
    let mut new_starts = wait_for_both_starts(world)?;
    new_starts.retain(|start| start.program != FIRST_PROGRAM);
    let new_start = new_starts.pop();
    new_start.ok_or_else(|| "only the first agent started again".to_owned())
}

fn check_new_agent(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let agent = find_agent_program(&captured(captures, 0)?)?;
    let title = world.last_title()?;
    let first_folder = world.agents.agent(&title)?.folder;
    let start = find_start_of_new_agent(world)?;
    if start.program != agent.program || start.folder != first_folder {
        let place = first_folder.display();
        return Err(format!("{start:?} is not in {place}"));
    }
    Ok(())
}

fn check_new_agent_knows(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let text = captured(captures, 0)?;
    let prompt = find_start_of_new_agent(world)?.prompt;
    if !prompt.contains(&text) {
        return Err(format!("the new agent was told {prompt:?}"));
    }
    Ok(())
}

pub const AGENT_HANDOVER_STEPS: &[StepDefinition<TaskWindowWorld>] = &[
    StepDefinition {
        pattern: "it has finished its work",
        handler: finish_the_work,
    },
    StepDefinition {
        pattern: concat!(
            "the user chooses {string} in its chat ",
            "and writes {string}",
        ),
        handler: write_to_another_agent,
    },
    StepDefinition {
        pattern: "a second agent of {string} starts",
        handler: check_second_start,
    },
    StepDefinition {
        pattern: "the new agent is {string} and works in the same folder",
        handler: check_new_agent,
    },
    StepDefinition {
        pattern: "it knows the message {string}",
        handler: check_new_agent_knows,
    },
];
