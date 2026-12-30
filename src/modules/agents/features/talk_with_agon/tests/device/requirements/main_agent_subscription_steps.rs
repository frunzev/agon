use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::choose_agent::device::requirements::agent_subscription_names::read_name;
use crate::support::requirements::agent_choice_names::find_agent_program;
use crate::support::requirements::agent_starts::read_agent_starts;
use crate::support::requirements::agon_items::{TASK_KIND, create_command};
use crate::support::requirements::agon_talk::AGON_KEY;
use crate::support::requirements::main_agent_world::MainAgentWorld;
use crate::support::requirements::runners_steps::captured;

const TASK_TITLE: &str = "Fix the login bug";
const AGENT_OPENING: &str = " with ";
const OWN_AGENT_OPENING: &str = "The user chose ";

pub fn give_to_subscription_requested(
    world: &mut MainAgentWorld,
    request: &str,
) -> Result<bool, String> {
    let Some((_, agent_name)) = request.split_once(AGENT_OPENING) else {
        return Ok(false);
    };
    let mut creation = create_command(world.fleet()?, TASK_KIND, TASK_TITLE)?;
    creation["task"]["doer"] = read_name(agent_name)?.describe_doer();
    world.watch_commands(request, &[creation])?;
    Ok(true)
}

fn check_task_agent(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let task = world.find_saved_item(TASK_KIND, TASK_TITLE)?;
    let expected = read_name(&captured(captures, 0)?)?.describe_doer();
    if task["doer"] == expected {
        return Ok(());
    }
    Err(format!("the task is for {}", task["doer"]))
}

fn choose_agent_of_agon(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let agent = find_agent_program(&captured(captures, 0)?)?;
    world.talk.agent_kind = Some(agent.kind);
    Ok(())
}

fn check_agon_knows_default(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let agent = find_agent_program(&captured(captures, 0)?)?;
    let records = world.fleet()?.records_folder();
    let starts = read_agent_starts(records, AGON_KEY)?;
    let start = starts.first().ok_or("Agon was never started")?;
    let choice_fields = json!({ "agent": agent.kind });
    let expected = format!("{OWN_AGENT_OPENING}{choice_fields}");
    if start.program == agent.program && start.prompt.contains(&expected) {
        return Ok(());
    }
    Err(format!("{} was told {:?}", start.program, start.prompt))
}

pub const MAIN_AGENT_SUBSCRIPTION_STEPS: &[StepDefinition<MainAgentWorld>] = &[
    StepDefinition {
        pattern: "a task for {string} is saved",
        handler: check_task_agent,
    },
    StepDefinition {
        pattern: "the user chose {string} as the agent of Agon",
        handler: choose_agent_of_agon,
    },
    StepDefinition {
        pattern: concat!(
            "Agon knows that {string} gets the tasks ",
            "without a named agent",
        ),
        handler: check_agon_knows_default,
    },
];
