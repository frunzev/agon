use serde_json::{Value, json};

use crate::support::json_text::read_text;
use crate::support::requirements::agon_items::{TASK_KIND, list_command};
use crate::support::requirements::agon_talk::write_note;
use crate::support::requirements::agon_workspaces::{
    WorkspaceTasks, describe_listings, list_tasks_everywhere,
};
use crate::support::requirements::main_agent_world::MainAgentWorld;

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
