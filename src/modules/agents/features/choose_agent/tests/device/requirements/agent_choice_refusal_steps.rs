use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::device::requirements::agent_choice_world::AgentChoiceWorld;
use crate::support::error_description::describe;
use crate::support::requirements::agent_choice_names::identify_model;
use crate::support::requirements::runners_steps::captured;

fn save_with_model(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let mut doer = world.planned_doer()?;
    doer["model"] = json!(identify_model(&captured(captures, 0)?)?);
    world.refusal = world.create_task(&doer).err();
    Ok(())
}

fn check_server_refusal(
    world: &mut AgentChoiceWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let doer = world.planned_doer()?;
    let refusal = world.refusal.clone().ok_or("the task was accepted")?;
    if !refusal.contains("model") {
        return Err(format!("{doer} was refused for {refusal}"));
    }
    Ok(())
}

fn check_no_task_saved(
    world: &mut AgentChoiceWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let stored = world.fleet()?.server.read_stored_state()?;
    let tasks = serde_json::to_value(&stored.tasks).map_err(describe)?;
    if !stored.tasks.is_empty() {
        return Err(format!("the server saved {tasks}"));
    }
    Ok(())
}

pub const REFUSAL_STEPS: &[StepDefinition<AgentChoiceWorld>] = &[
    StepDefinition {
        pattern: "a client saves it with the model {string}",
        handler: save_with_model,
    },
    StepDefinition {
        pattern: "the server refuses the task",
        handler: check_server_refusal,
    },
    StepDefinition {
        pattern: "no task is saved",
        handler: check_no_task_saved,
    },
];
