use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::support::requirements::fleet_work::CLAIM_LIMIT;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::task_window_world::TaskWindowWorld;
use crate::support::waiting::wait_for;

fn start_agent_running_command(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    world.start_working_agent(&title)?;
    let command = captured(captures, 1)?;
    let begin = json!({ "order": "begin_command", "command": command });
    world.agents.order(&title, &begin)
}

fn start_working_agent(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_working_agent(&captured(captures, 0)?)
}

pub fn write_message(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    world.agents.send_message(&title, &captured(captures, 0)?)
}

fn write_two_messages(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    table: &DataTable,
) -> Result<(), String> {
    write_message(world, captures, table)?;
    let title = world.last_title()?;
    world.agents.send_message(&title, &captured(captures, 1)?)
}

fn check_message_received(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    let text = captured(captures, 1)?;
    world.agents.wait_for_message(&title, &text)?;
    Ok(())
}

fn check_works_without_restart(
    world: &mut TaskWindowWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    world.agents.check_goes_on_working(&title)
}

fn check_answer_refers_to(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    world
        .agents
        .wait_for_agent_text(&title, &captured(captures, 0)?)
}

fn check_message_order(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let earlier = captured(captures, 0)?;
    let later = captured(captures, 1)?;
    let heard_text = world.wait_for_two_messages(&earlier, &later)?;
    if heard_text.find(&earlier) > heard_text.find(&later) {
        return Err(format!("the agent heard {heard_text:?}"));
    }
    Ok(())
}

fn queue_task(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    world.save_task(&title)?;
    world.agents.queue_run(&title)
}

fn start_queued_agent(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.agents.start_agent(&captured(captures, 0)?)
}

fn check_prompt_holds_message(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let message = captured(captures, 0)?;
    let prompt = world.read_only_start_prompt()?;
    if !prompt.contains(&message) {
        return Err(format!("the agent was told {prompt:?}"));
    }
    Ok(())
}

fn start_asking_agent(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_working_agent(&captured(captures, 0)?)?;
    world.question = Some(captured(captures, 1)?);
    Ok(())
}

fn offer_answers(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    let question = world.question.clone().ok_or("nothing is asked")?;
    let ask = json!({
        "order": "ask_question",
        "question": question,
        "choices": [captured(captures, 0)?, captured(captures, 1)?],
    });
    world.agents.order(&title, &ask)?;
    wait_for(CLAIM_LIMIT, "the question in the chat", || {
        let run = world.agents.read_run(&title)?;
        Ok((!run["steps"][0]["question"].is_null()).then_some(()))
    })
}

fn pick_answer(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    let run = world.agents.read_run(&title)?;
    let answer = json!({
        "command": "answer_person_step",
        "run_id": run["id"],
        "step_name": run["steps"][0]["name"],
        "answer": captured(captures, 0)?,
    });
    world.agents.fleet()?.run(&answer)?;
    Ok(())
}

fn check_answer_received(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    let expected = json!({ "answer": captured(captures, 1)? });
    world.agents.wait_until_heard(&title, &expected)
}

pub const AGENT_MESSAGE_STEPS: &[StepDefinition<TaskWindowWorld>] = &[
    StepDefinition {
        pattern: "the agent of {string} is running {string}",
        handler: start_agent_running_command,
    },
    StepDefinition {
        pattern: "the agent of {string} is working",
        handler: start_working_agent,
    },
    StepDefinition {
        pattern: "the user writes {string} in the chat box",
        handler: write_message,
    },
    StepDefinition {
        pattern: "the user wrote {string} in its chat box",
        handler: write_message,
    },
    StepDefinition {
        pattern: "the user writes {string} and then {string} in the chat box",
        handler: write_two_messages,
    },
    StepDefinition {
        pattern: "the agent of {string} receives {string}",
        handler: check_message_received,
    },
    StepDefinition {
        pattern: "the agent keeps working without restarting",
        handler: check_works_without_restart,
    },
    StepDefinition {
        pattern: "it keeps working without restarting",
        handler: check_works_without_restart,
    },
    StepDefinition {
        pattern: "the agent's next answer refers to {string}",
        handler: check_answer_refers_to,
    },
    StepDefinition {
        pattern: "the agent receives {string} before {string}",
        handler: check_message_order,
    },
    StepDefinition {
        pattern: "the task {string} waits for a runner",
        handler: queue_task,
    },
    StepDefinition {
        pattern: "a runner starts the agent of {string}",
        handler: start_queued_agent,
    },
    StepDefinition {
        pattern: "the agent receives {string}",
        handler: check_prompt_holds_message,
    },
    StepDefinition {
        pattern: "the agent of {string} asks {string}",
        handler: start_asking_agent,
    },
    StepDefinition {
        pattern: "it offers the answers {string} and {string}",
        handler: offer_answers,
    },
    StepDefinition {
        pattern: "the user taps {string}",
        handler: pick_answer,
    },
    StepDefinition {
        pattern: "the agent of {string} receives the answer {string}",
        handler: check_answer_received,
    },
];
