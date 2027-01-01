use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::error_description::describe;
use crate::support::requirements::agent_starts::{
    AgentStart, find_only_living_agent,
};
use crate::support::requirements::fleet_work::{
    CHANGE_REQUEST_FILE_NAME, CLAIM_LIMIT, let_agent_change_file,
};
use crate::support::requirements::runner_quit_steps::wait_for_agent_at_work;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::runners_world::RunnersWorld;
use crate::support::requirements::unfinished_work_checks::check_agent_started_with_change;
use crate::support::waiting::wait_for;

const LAST_WORDS: &str = "written just before the end";

pub fn find_working_agent(
    world: &mut RunnersWorld,
    agent_key: &str,
) -> Result<AgentStart, String> {
    let records = world.fleet()?.records_folder();
    let mut start = wait_for(CLAIM_LIMIT, "the agent to go on", || {
        find_only_living_agent(records, agent_key)
    })?;
    if let Some(engine) = &world.sandbox_engine {
        let folder = engine.find_on_computer(&start.folder);
        start.folder = folder.map_err(describe)?;
    }
    Ok(start)
}

fn let_agent_change_now(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let changed_path = captured(captures, 0)?;
    let agent_key = wait_for_agent_at_work(world, 0)?;
    let change = (changed_path.as_str(), LAST_WORDS);
    let request = CHANGE_REQUEST_FILE_NAME;
    let_agent_change_file(world.fleet()?, &agent_key, request, change)?;
    world.changed_file = Some((changed_path, LAST_WORDS.to_owned()));
    Ok(())
}

fn check_next_agent(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let changed_path = captured(captures, 0)?;
    let agent_key = wait_for_agent_at_work(world, 1)?;
    let start = find_working_agent(world, &agent_key)?;
    check_agent_started_with_change(&start, (&changed_path, LAST_WORDS))
}

pub const SANDBOX_RESCUE_STEPS: &[StepDefinition<RunnersWorld>] = &[
    StepDefinition {
        pattern: "the agent just changed {string}",
        handler: let_agent_change_now,
    },
    StepDefinition {
        pattern: "the next agent starts with the change to {string}",
        handler: check_next_agent,
    },
];
