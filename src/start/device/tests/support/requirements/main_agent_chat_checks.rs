use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::requirements::agent_starts::read_agent_starts;
use crate::support::requirements::agon_talk::AGON_KEY;
use crate::support::requirements::fleet_work::show_run;
use crate::support::requirements::main_agent_chat_steps::{
    AGON_OPENING, COMMIT_MESSAGE, OAUTH_MESSAGE, TASK_ANSWER,
    UNTOUCHED_TASK_TITLE, finish_turn,
};
use crate::support::requirements::main_agent_world::{
    MainAgentWorld, TaskAgent,
};
use crate::support::requirements::runners_steps::captured;

fn count_readers(
    world: &mut MainAgentWorld,
    text: &str,
) -> Result<usize, String> {
    let message = format!("{AGON_OPENING}{text}");
    let starts = read_agent_starts(world.fleet()?.records_folder(), AGON_KEY)?;
    let readers = starts
        .iter()
        .filter(|start| start.prompt.trim_end().ends_with(&message));
    Ok(readers.count())
}

pub fn check_every_agent_read(
    world: &mut MainAgentWorld,
    titles: &[String],
    text: &str,
) -> Result<(), String> {
    for title in titles {
        let task_agent = world.find_task_agent(title)?;
        finish_turn(world, &task_agent, TASK_ANSWER)?;
        let chat = read_chat(world, &task_agent)?;
        if !chat.contains(text) {
            return Err(format!("{title} got no message: {chat}"));
        }
    }
    let reader_count = count_readers(world, text)?;
    if reader_count == titles.len() {
        return Ok(());
    }
    Err(format!("{reader_count} agents read {text:?}"))
}

fn read_chat(
    world: &mut MainAgentWorld,
    task_agent: &TaskAgent,
) -> Result<String, String> {
    let run = show_run(world.fleet()?, &task_agent.run_id)?;
    Ok(run["chat"].to_string())
}

fn check_left_work_told(
    world: &mut MainAgentWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let note = world.read_answer.clone().ok_or("no agent answered")?;
    if !note.contains("only the tests") {
        return Err(format!("the agent answered {note}"));
    }
    world.hear_words(&note, "Only the tests are left")?;
    check_words(world, "Only the tests are left")
}

pub fn check_words(
    world: &mut MainAgentWorld,
    expected_words: &str,
) -> Result<(), String> {
    let words = world.read_last_words()?;
    if words.contains(expected_words) {
        return Ok(());
    }
    Err(format!("Agon said {words:?}"))
}

fn check_answer_names(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    check_words(world, &captured(captures, 0)?)
}

fn check_agent_and_runner_told(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    let runner_name = captured(captures, 1)?;
    check_words(
        world,
        &format!("Claude Code works on {title} on {runner_name}"),
    )
}

fn check_told_done(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    check_words(world, &format!("{} is done", captured(captures, 0)?))
}

fn check_oauth_read(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    check_every_agent_read(world, &[captured(captures, 0)?], OAUTH_MESSAGE)
}

fn check_others_untouched(
    world: &mut MainAgentWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let untouched = world.find_task_agent(UNTOUCHED_TASK_TITLE)?;
    let chat = read_chat(world, &untouched)?;
    if chat.contains(AGON_OPENING) {
        return Err(format!("another agent got a message: {chat}"));
    }
    Ok(())
}

fn check_both_commit(
    world: &mut MainAgentWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let titles: Vec<String> = world.task_agents.keys().cloned().collect();
    check_every_agent_read(world, &titles, COMMIT_MESSAGE)
}

pub const CHAT_CHECK_STEPS: &[StepDefinition<MainAgentWorld>] = &[
    StepDefinition {
        pattern: "Agon tells the user that only the tests are left",
        handler: check_left_work_told,
    },
    StepDefinition {
        pattern: "Agon answers with {string}",
        handler: check_answer_names,
    },
    StepDefinition {
        pattern: "Agon answers that Claude Code works on {string} on {string}",
        handler: check_agent_and_runner_told,
    },
    StepDefinition {
        pattern: "Agon answers that {string} is done",
        handler: check_told_done,
    },
    StepDefinition {
        pattern: "the agent of {string} reads a message to use OAuth",
        handler: check_oauth_read,
    },
    StepDefinition {
        pattern: "the agents of other tasks get no message",
        handler: check_others_untouched,
    },
    StepDefinition {
        pattern: "both agents read a message to commit their work",
        handler: check_both_commit,
    },
];
