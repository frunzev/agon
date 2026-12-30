use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::run_task::device::requirements::late_message_steps::finish_after_reading;
use crate::support::requirements::agent_runs::{RETRY_COMMAND, STOP_COMMAND};
use crate::support::requirements::agent_starts::{
    AgentStart, read_agent_starts,
};
use crate::support::requirements::fleet_work::CLAIM_LIMIT;
use crate::support::requirements::refusals::check_refusal_words;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::task_window_world::TaskWindowWorld;
use crate::support::requirements::terminal_shells::is_process_running;
use crate::support::waiting::wait_for;

const STARTS_AFTER_STOP: usize = 2;

fn stop_working_agent(
    world: &mut TaskWindowWorld,
    title: &str,
) -> Result<(), String> {
    world.agents.check_goes_on_working(title)?;
    world.agents.change_run(title, STOP_COMMAND)
}

fn stop_and_retry(
    world: &mut TaskWindowWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    stop_working_agent(world, &title)?;
    world.agents.change_run(&title, RETRY_COMMAND)
}

fn stop_and_write(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    stop_working_agent(world, &title)?;
    world.agents.send_message(&title, &captured(captures, 0)?)
}

fn stop_before_a_runner_takes_it(
    world: &mut TaskWindowWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    world.agents.change_run(&title, STOP_COMMAND)
}

fn stop_and_start_again(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    table: &DataTable,
) -> Result<(), String> {
    stop_before_a_runner_takes_it(world, captures, table)?;
    let title = world.last_title()?;
    world.stopped_run_id = Some(world.agents.run_id(&title)?);
    world.agents.queue_run(&title)
}

fn write_to_the_stopped_run(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let run_id = world.stopped_run_id.clone().ok_or("no run was stopped")?;
    let text = captured(captures, 0)?;
    world.refusal = world.agents.send_message_to_run(&run_id, &text).err();
    Ok(())
}

fn check_message_refused(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    check_refusal_words(world.refusal.as_deref(), captures)
}

fn list_starts(
    world: &mut TaskWindowWorld,
    title: &str,
) -> Result<Vec<AgentStart>, String> {
    let agent_key = world.agents.agent(title)?.key;
    let records = world.agents.fleet()?.records_folder();
    read_agent_starts(records, &agent_key)
}

fn check_next_agent_works_alone(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    let starts = wait_for(CLAIM_LIMIT, "the next agent to start", || {
        let starts = list_starts(world, &title)?;
        Ok((starts.len() == STARTS_AFTER_STOP).then_some(starts))
    })?;

    let mut working_agents = Vec::new();
    for start in starts {
        if is_process_running(&start.process_id)? {
            working_agents.push(start);
        }
    }
    if working_agents.len() != 1 {
        return Err(format!("these agents work at once: {working_agents:?}"));
    }
    Ok(())
}

fn check_received_once(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    table: &DataTable,
) -> Result<(), String> {
    finish_after_reading(world, captures, table)?;

    let message = captured(captures, 0)?;
    let title = world.last_title()?;
    let mut heard_messages = world.agents.read_heard(&title)?;
    heard_messages.retain(|heard| heard["message"] == message.as_str());
    if heard_messages.len() != 1 {
        return Err(format!("the agents heard {heard_messages:?}"));
    }
    Ok(())
}

pub const STOPPED_AGENT_STEPS: &[StepDefinition<TaskWindowWorld>] = &[
    StepDefinition {
        pattern: "the user presses Stop and at once Retry",
        handler: stop_and_retry,
    },
    StepDefinition {
        pattern: "the user presses Stop and at once writes {string}",
        handler: stop_and_write,
    },
    StepDefinition {
        pattern: "the user pressed Stop before a runner took the task",
        handler: stop_before_a_runner_takes_it,
    },
    StepDefinition {
        pattern: "the user pressed Stop and started the task again",
        handler: stop_and_start_again,
    },
    StepDefinition {
        pattern: "the user writes {string} in the chat of the stopped run",
        handler: write_to_the_stopped_run,
    },
    StepDefinition {
        pattern: "the message is refused with {string}",
        handler: check_message_refused,
    },
    StepDefinition {
        pattern: concat!(
            "a new agent of {string} starts ",
            "once the stopped one has ended",
        ),
        handler: check_next_agent_works_alone,
    },
    StepDefinition {
        pattern: "it alone receives {string}, once",
        handler: check_received_once,
    },
];
