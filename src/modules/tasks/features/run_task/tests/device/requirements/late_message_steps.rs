use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::support::requirements::agent_message_steps::write_message;
use crate::support::requirements::agent_starts::read_agent_starts;
use crate::support::requirements::approvals_world::{APPROVED, DENIED};
use crate::support::requirements::fleet_work::CLAIM_LIMIT;
use crate::support::requirements::push_steps::change_a_file_and_finish;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::task_window_world::TaskWindowWorld;
use crate::support::requirements::terminal_shells::wait_until_process_ends;
use crate::support::shown_approvals::decide_as_shown;
use crate::support::waiting::wait_for;

const PERSON_AUTHOR: &str = "you";

fn wait_to_run_command(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    let command = captured(captures, 1)?;
    world.start_working_agent(&title)?;
    let run = json!({ "order": "run_command", "command": command });
    world.agents.order(&title, &run)?;
    world.agents.wait_for_approval_of(&title)?;
    Ok(())
}

fn write_message_and_stop(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    table: &DataTable,
) -> Result<(), String> {
    write_message(world, captures, table)?;
    let title = world.last_title()?;
    stop_agent(world, &title)
}

pub fn stop_agent(
    world: &mut TaskWindowWorld,
    title: &str,
) -> Result<(), String> {
    let agent = world.agents.agent(title)?;
    let stop = json!({ "command": "cancel_run", "run_id": agent.run_id });
    let fleet = world.agents.fleet()?;
    fleet.run(&stop)?;
    for start in read_agent_starts(fleet.records_folder(), &agent.key)? {
        wait_until_process_ends(&start.process_id)?;
    }
    Ok(())
}

fn wait_to_push(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    world.start_working_agent(&title)?;
    change_a_file_and_finish(&mut world.agents, &title)?;
    world.agents.wait_for_approval_of(&title)?;
    Ok(())
}

fn write_message_and_decide_push(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    decision: &str,
) -> Result<(), String> {
    let title = world.last_title()?;
    world.agents.send_message(&title, &captured(captures, 0)?)?;

    let approval_id = world.agents.wait_for_approval_of(&title)?;
    let fleet = world.agents.fleet()?;
    decide_as_shown(|command| fleet.run(command), &approval_id, decision)?;
    Ok(())
}

fn write_message_and_approve_push(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    write_message_and_decide_push(world, captures, APPROVED)
}

fn write_message_and_deny_push(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    write_message_and_decide_push(world, captures, DENIED)
}

pub fn wait_until_agent_goes_on(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    let message = captured(captures, 0)?;
    world.agents.wait_for_message(&title, &message)?;
    Ok(())
}

pub fn finish_after_reading(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    table: &DataTable,
) -> Result<(), String> {
    wait_until_agent_goes_on(world, captures, table)?;
    let title = world.last_title()?;
    finish_task(world, &title)
}

pub fn finish_task(
    world: &mut TaskWindowWorld,
    title: &str,
) -> Result<(), String> {
    world.agents.order(title, &json!({ "order": "finish" }))?;
    world.agents.wait_for_run_status(title, "done")?;
    Ok(())
}

fn list_unread_texts(run: &Value) -> Vec<String> {
    let mut unread_texts = Vec::new();
    for message in run["chat"].as_array().into_iter().flatten() {
        let is_from_person = message["author"] == PERSON_AUTHOR;
        if is_from_person && message["read_at"].is_null() {
            let text = message["text"].as_str().unwrap_or_default();
            unread_texts.push(text.to_owned());
        }
    }
    unread_texts
}

pub fn wait_until_read(
    world: &mut TaskWindowWorld,
    title: &str,
    message: &str,
) -> Result<(), String> {
    let expected_text = message.to_owned();
    wait_for(CLAIM_LIMIT, "the message to show as read", || {
        let unread_texts = list_unread_texts(&world.agents.read_run(title)?);
        Ok((!unread_texts.contains(&expected_text)).then_some(()))
    })
}

fn check_message_read(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    wait_until_read(world, &title, &captured(captures, 0)?)
}

fn check_message_not_read(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    let expected_texts = [captured(captures, 0)?];
    let unread_texts = list_unread_texts(&world.agents.read_run(&title)?);
    if unread_texts != expected_texts {
        return Err(format!("{unread_texts:?} are shown as not read"));
    }
    Ok(())
}

fn check_received_once_each(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    let earlier = captured(captures, 0)?;
    let later = captured(captures, 1)?;
    world.wait_for_two_messages(&earlier, &later)?;
    finish_task(world, &title)?;

    let heard_text = world.wait_for_two_messages(&earlier, &later)?;
    for text in [earlier, later] {
        if heard_text.matches(&text).count() != 1 {
            return Err(format!("the agent heard {heard_text:?}"));
        }
    }
    Ok(())
}

fn check_both_messages_read(
    world: &mut TaskWindowWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    let unread_texts = list_unread_texts(&world.agents.read_run(&title)?);
    if !unread_texts.is_empty() {
        return Err(format!("{unread_texts:?} are shown as not read"));
    }
    Ok(())
}

pub const LATE_MESSAGE_STEPS: &[StepDefinition<TaskWindowWorld>] = &[
    StepDefinition {
        pattern: "the agent of {string} waits for approval to run {string}",
        handler: wait_to_run_command,
    },
    StepDefinition {
        pattern: "the user wrote {string} in its chat box and pressed Stop",
        handler: write_message_and_stop,
    },
    StepDefinition {
        pattern: "the push of the agent of {string} waits for approval",
        handler: wait_to_push,
    },
    StepDefinition {
        pattern: concat!(
            "the user wrote {string} in its chat box ",
            "and approved the push",
        ),
        handler: write_message_and_approve_push,
    },
    StepDefinition {
        pattern: concat!(
            "the user writes {string} in its chat box ",
            "and denies the push",
        ),
        handler: write_message_and_deny_push,
    },
    StepDefinition {
        pattern: "the agent went on by itself with {string}",
        handler: wait_until_agent_goes_on,
    },
    StepDefinition {
        pattern: "the agent goes on by itself with {string}",
        handler: wait_until_agent_goes_on,
    },
    StepDefinition {
        pattern: "the agent read {string} and finished",
        handler: finish_after_reading,
    },
    StepDefinition {
        pattern: "the chat shows {string} as not read",
        handler: check_message_not_read,
    },
    StepDefinition {
        pattern: "the chat shows {string} as read",
        handler: check_message_read,
    },
    StepDefinition {
        pattern: "the agent receives {string} and {string} once each",
        handler: check_received_once_each,
    },
    StepDefinition {
        pattern: "the chat shows both messages as read",
        handler: check_both_messages_read,
    },
];
