use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::agent_subscription_names::read_name;
use crate::agon_items::{TASK_KIND, create_command};
use crate::main_agent_world::MainAgentWorld;
use crate::runners_steps::captured;

const TASK_TITLE: &str = "Fix the login bug";
const AGENT_OPENING: &str = " with ";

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

pub const MAIN_AGENT_SUBSCRIPTION_STEPS: &[StepDefinition<MainAgentWorld>] =
    &[StepDefinition {
        pattern: "a task for {string} is saved",
        handler: check_task_agent,
    }];
