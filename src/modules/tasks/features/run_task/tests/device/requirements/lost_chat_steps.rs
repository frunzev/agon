use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::run_task::device::requirements::late_message_steps::{
    finish_after_reading, stop_agent, wait_until_agent_goes_on,
    wait_until_read,
};
use crate::support::requirements::agent_starts::read_agent_starts;
use crate::support::requirements::fleet_work::{
    CLAIM_LIMIT, write_agent_request,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::task_window_world::TaskWindowWorld;
use crate::support::waiting::wait_for;

const LOST_CHAT_FILE_NAME: &str = "lost";
const RESUME_OPTION: &str = "--resume";

fn finish_and_lose_chat(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    table: &DataTable,
) -> Result<(), String> {
    finish_after_reading(world, captures, table)?;
    let title = world.last_title()?;
    let key = world.agents.agent(&title)?.key;
    write_agent_request(world.agents.fleet()?, &key, LOST_CHAT_FILE_NAME, "")
}

fn stop_after_reading(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    table: &DataTable,
) -> Result<(), String> {
    wait_until_agent_goes_on(world, captures, table)?;
    let title = world.last_title()?;
    wait_until_read(world, &title, &captured(captures, 0)?)?;
    stop_agent(world, &title)
}

fn try_again(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let run_id = world.agents.run_id(&captured(captures, 0)?)?;
    let retry = json!({ "command": "retry_run", "run_id": run_id });
    world.agents.fleet()?.run(&retry)?;
    Ok(())
}

fn check_starts_again_knowing(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let earlier = captured(captures, 0)?;
    let newest = captured(captures, 1)?;
    let key = world.agents.agent(&world.last_title()?)?.key;
    let records = world.agents.fleet()?.records_folder();
    wait_for(CLAIM_LIMIT, "the agent to start again", || {
        for start in read_agent_starts(records, &key)? {
            let resumed =
                start.arguments.iter().any(|text| text == RESUME_OPTION);
            let knows_chat = start.prompt.contains(&earlier)
                && start.prompt.contains(&newest);
            if !resumed && knows_chat {
                return Ok(Some(()));
            }
        }
        Ok(None)
    })
}

fn check_goes_on_without_error(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    let greeting = "back at work";
    let run = world.agents.wait_for_run_status(&title, "running")?;
    if !run["failure"].is_null() {
        return Err(format!("the run shows {}", run["failure"]));
    }
    let say = json!({ "order": "say", "text": greeting });
    world.agents.order(&title, &say)?;
    world.agents.wait_for_agent_text(&title, greeting)
}

pub const LOST_CHAT_STEPS: &[StepDefinition<TaskWindowWorld>] = &[
    StepDefinition {
        pattern: "the agent read {string}, finished and lost the chat",
        handler: finish_and_lose_chat,
    },
    StepDefinition {
        pattern: "the agent read {string} and was stopped",
        handler: stop_after_reading,
    },
    StepDefinition {
        pattern: "the user tries {string} again",
        handler: try_again,
    },
    StepDefinition {
        pattern: "the agent starts again with {string} and {string}",
        handler: check_starts_again_knowing,
    },
    StepDefinition {
        pattern: "the task {string} goes on without an error",
        handler: check_goes_on_without_error,
    },
];
