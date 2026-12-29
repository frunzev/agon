use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::agon_items::{TASK_KIND, list_command};
use crate::agon_talk::{AGON_KEY, plan_answer, read_last_message, write_note};
use crate::agon_workspaces::{
    WorkspaceTasks, describe_listings, find_workspace_of,
    list_tasks_everywhere,
};
use crate::fleet_text::read_text;
use crate::fleet_work::{CLAIM_LIMIT, show_run};
use crate::main_agent_chat_checks::check_words;
use crate::main_agent_world::{MainAgentWorld, TaskAgent};
use crate::runners_steps::{captured, captured_pair};
use crate::waiting::wait_for;

pub const AGON_OPENING: &str = "Agon: ";
pub const OAUTH_MESSAGE: &str = "use OAuth";
pub const COMMIT_MESSAGE: &str = "commit your work";
const LEFT_QUESTION: &str = "what is left?";
pub const UNTOUCHED_TASK_TITLE: &str = "Write docs";
pub const TASK_ANSWER: &str = "I will do it";
const JOB_DELETION_OPENING: &str = "delete the job ";

pub fn write_to_task_agents(
    world: &mut MainAgentWorld,
    request: &str,
    titles: &[&str],
    text: &str,
) -> Result<(), String> {
    let everywhere = list_tasks_everywhere(world, request)?;
    let mut messages = Vec::new();
    for title in titles {
        messages.push(json!({
            "command": "send_chat_message",
            "workspace_id": find_workspace_of(&everywhere, title)?,
            "run_id": world.find_task_agent(title)?.run_id,
            "text": format!("{AGON_OPENING}{text}"),
        }));
    }
    world.watch_commands(&describe_listings(&everywhere), &messages)?;
    Ok(())
}

pub fn tell_oauth(
    world: &mut MainAgentWorld,
    request: &str,
    title: &str,
) -> Result<(), String> {
    write_to_task_agents(world, request, &[title], OAUTH_MESSAGE)
}

pub fn tell_all_to_commit(
    world: &mut MainAgentWorld,
    request: &str,
) -> Result<(), String> {
    let titles: Vec<String> = world.task_agents.keys().cloned().collect();
    let titles: Vec<&str> = titles.iter().map(String::as_str).collect();
    write_to_task_agents(world, request, &titles, COMMIT_MESSAGE)
}

pub fn finish_turn(
    world: &mut MainAgentWorld,
    task_agent: &TaskAgent,
    answer: &str,
) -> Result<(), String> {
    let fleet = world.fleet()?;
    plan_answer(fleet, AGON_KEY, answer)?;
    plan_answer(fleet, &task_agent.key, answer)?;
    wait_for(CLAIM_LIMIT, "the task's agent to answer", || {
        let run = show_run(fleet, &task_agent.run_id)?;
        let has_answered =
            run["status"] == "done" && read_last_message(&run) == answer;
        Ok(has_answered.then_some(()))
    })
}

pub fn ask_what_is_running(
    world: &mut MainAgentWorld,
    question: &str,
) -> Result<(), String> {
    let everywhere = list_tasks_everywhere(world, question)?;
    let list_devices = json!({ "command": "list_devices" });
    let devices = world
        .watch_commands(&describe_listings(&everywhere), &[list_devices])?;
    let mut sentences = Vec::new();
    for place in &everywhere {
        sentences.extend(describe_working_agents(place, &devices[0])?);
    }
    let note = write_note(&json!({ "results": devices }));
    world.hear_words(&note, &sentences.join(". "))
}

fn describe_working_agents(
    place: &WorkspaceTasks,
    devices: &Value,
) -> Result<Vec<String>, String> {
    let mut sentences = Vec::new();
    for entry in place.listing["tasks"].as_array().into_iter().flatten() {
        let current_step = &entry["latest_run"]["current_step"];
        let listed_devices = devices.as_array().into_iter().flatten();
        let mut runners = listed_devices.map(|listed| &listed["device"]);
        let runner =
            runners.find(|device| device["id"] == current_step["runner"]);
        if let Some(runner) = runner {
            sentences.push(format!(
                "{} works on {} on {} in {}",
                name_agent(&entry["task"]),
                read_text(&entry["task"], "/title")?,
                read_text(runner, "/name")?,
                place.workspace_name,
            ));
        }
    }
    Ok(sentences)
}

fn name_agent(task: &Value) -> &str {
    match task["doer"]["agent"].as_str() {
        Some("claude_code") => "Claude Code",
        _ => "Another agent",
    }
}

pub fn ask_for_state(
    world: &mut MainAgentWorld,
    question: &str,
) -> Result<(), String> {
    let look_up = list_command(world.fleet()?, TASK_KIND);
    let listings = world.watch_commands(question, &[look_up])?;
    let mut sentences = Vec::new();
    for entry in listings[0]["tasks"].as_array().into_iter().flatten() {
        let title = read_text(&entry["task"], "/title")?;
        let status = read_text(&entry["latest_run"], "/status")?;
        sentences.push(format!("{title} is {status}"));
    }
    let note = write_note(&json!({ "results": listings }));
    world.hear_words(&note, &sentences.join(". "))
}

fn start_one_agent(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_task_agent(UNTOUCHED_TASK_TITLE)?;
    world.start_task_agent(&captured(captures, 0)?)?;
    Ok(())
}

fn start_two_agents(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_task_agent(&captured(captures, 0)?)?;
    world.start_task_agent(&captured(captures, 1)?)?;
    Ok(())
}

fn start_agent_on_runner(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let (title, runner_name) = captured_pair(captures)?;
    world.start_task_agent_on(&title, &runner_name)?;
    Ok(())
}

fn keep_only_runner_busy(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.talk.shares_the_runner = true;
    world.fleet()?.slot_capacity = 1;
    let (runner, title) = captured_pair(captures)?;
    world.start_task_agent_on(&title, &runner).map(|_agent| ())
}

fn check_only_running_task(
    world: &mut MainAgentWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    if world.task_agents.len() == 1 {
        return Ok(());
    }
    Err("another task is running".to_owned())
}

fn hear_that_it_runs(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_task_agent(&captured(captures, 0)?)?;
    ask_for_state(world, "is it running?")?;
    check_words(world, &format!("{} is running", captured(captures, 0)?))
}

fn finish_run(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let task_agent = world.find_task_agent(&captured(captures, 0)?)?;
    finish_turn(world, &task_agent, TASK_ANSWER)
}

fn ask_task_agent(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    world.start_task_agent(&title)?;
    write_to_task_agents(world, "ask what is left", &[&title], LEFT_QUESTION)
}

fn answer_as_task_agent(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    let answer = captured(captures, 1)?;
    if !world.task_agents.contains_key(&title) {
        world.start_task_agent(&title)?;
    }
    let task_agent = world.find_task_agent(&title)?;
    finish_turn(world, &task_agent, &answer)?;
    world.read_answer = Some(write_note(&json!({
        "answer_from_the_agent_of": title,
        "answer": answer,
    })));
    Ok(())
}

fn read_task_answer(
    world: &mut MainAgentWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let note = world.read_answer.clone().ok_or("no agent answered")?;
    let (_, job_and_ending) = note
        .split_once(JOB_DELETION_OPENING)
        .ok_or("the answer asks to delete no job")?;
    let (job, _) = job_and_ending
        .split_once('"')
        .ok_or("the answer never ends")?;
    world.save_item("job", job)?;
    world.hear_words(&note, "The agent asks to delete a job. Shall I?")
}

pub const CHAT_STEPS: &[StepDefinition<MainAgentWorld>] = &[
    StepDefinition {
        pattern: "the agent of {string} is working",
        handler: start_one_agent,
    },
    StepDefinition {
        pattern: "the agents of {string} and {string} are working",
        handler: start_two_agents,
    },
    StepDefinition {
        pattern: "a Claude Code agent works on {string} on {string}",
        handler: start_agent_on_runner,
    },
    StepDefinition {
        pattern: "{string} is the only runner and is busy with {string}",
        handler: keep_only_runner_busy,
    },
    StepDefinition {
        pattern: "no other task is running",
        handler: check_only_running_task,
    },
    StepDefinition {
        pattern: "Agon told the user that {string} is running",
        handler: hear_that_it_runs,
    },
    StepDefinition {
        pattern: "the run of {string} has finished since then",
        handler: finish_run,
    },
    StepDefinition {
        pattern: "Agon asked the agent of {string} what is left",
        handler: ask_task_agent,
    },
    StepDefinition {
        pattern: "the agent of {string} answers {string}",
        handler: answer_as_task_agent,
    },
    StepDefinition {
        pattern: "Agon reads that answer",
        handler: read_task_answer,
    },
];
