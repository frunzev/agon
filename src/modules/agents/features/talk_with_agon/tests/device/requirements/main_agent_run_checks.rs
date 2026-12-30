use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::support::json_text::read_text;
use crate::support::requirements::agent_starts::read_agent_starts;
use crate::support::requirements::agon_items::{
    PROJECT_KIND, TASK_KIND, WORKFLOW_KIND,
};
use crate::support::requirements::fleet_work::CLAIM_LIMIT;
use crate::support::requirements::main_agent_world::MainAgentWorld;
use crate::support::requirements::runners_steps::captured;
use crate::support::waiting::wait_for;
use crate::talk_with_agon::device::requirements::main_agent_run_steps::{
    DESIGN_NAME, DESIGNED_STEPS, RELEASED_TASK_TITLE,
};

fn check_design_saved(
    world: &mut MainAgentWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let workflow = world.find_saved_item(WORKFLOW_KIND, DESIGN_NAME)?;
    let steps = workflow["agents"].as_array().cloned().unwrap_or_default();
    let connections = &workflow["connections"];
    let mut previous_id = None;
    for ((id, name, _), step) in DESIGNED_STEPS.iter().zip(&steps) {
        if step["name"] != *name {
            return Err(format!("{name} is not saved in {workflow}"));
        }
        if let Some(previous_id) = previous_id {
            let link = json!([previous_id, id]);
            let links = connections.as_array().cloned().unwrap_or_default();
            let is_linked = links
                .iter()
                .any(|saved| json!([saved["from"], saved["to"]]) == link);
            if !is_linked {
                return Err(format!("{name} has another place: {workflow}"));
            }
        }
        previous_id = Some(id);
    }
    Ok(())
}

fn check_agents_explained(
    world: &mut MainAgentWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let words = world.read_last_words()?;
    for (_, name, task) in DESIGNED_STEPS {
        if !words.contains(name) || !words.contains(task) {
            return Err(format!("Agon does not explain {name}: {words}"));
        }
    }
    Ok(())
}

fn check_step_runner(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let step_name = captured(captures, 0)?;
    let runner_name = captured(captures, 1)?;
    let label = world.known_item()?.label;
    let workflow = world.find_saved_item(WORKFLOW_KIND, &label)?;
    let runner = world.fleet()?.runner(&runner_name)?;
    let runs_on = &workflow["agents"][0]["runs_on"];
    let is_set = workflow["agents"][0]["name"] == step_name
        && runs_on["device_id"] == runner.device_id;
    is_set.then_some(()).ok_or_else(|| workflow.to_string())
}

fn check_workflow_started(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let workflow_label = captured(captures, 0)?;
    let project_name = captured(captures, 1)?;
    let workflow = world.find_saved_item(WORKFLOW_KIND, &workflow_label)?;
    let project = world.find_saved_item(PROJECT_KIND, &project_name)?;
    let task = world.find_saved_item(TASK_KIND, RELEASED_TASK_TITLE)?;
    if task["doer"]["workflow_id"] != workflow["id"]
        || !task.to_string().contains(&read_text(&project, "/id")?)
    {
        return Err(format!("another task was started: {task}"));
    }
    world.find_newest_run(&read_text(&task, "/id")?)?;
    Ok(())
}

fn check_run_starts(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    let task = world.find_saved_item(TASK_KIND, &title)?;
    world.find_newest_run(&read_text(&task, "/id")?)?;
    Ok(())
}

fn check_run_goes_on(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let task_agent = world.find_task_agent(&captured(captures, 0)?)?;
    let records = world.fleet()?.records_folder().to_path_buf();
    wait_for(CLAIM_LIMIT, "the agent to start again", || {
        let starts = read_agent_starts(&records, &task_agent.key)?;
        Ok((starts.len() > 1).then_some(()))
    })
}

fn check_run_stops(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let task_agent = world.find_task_agent(&captured(captures, 0)?)?;
    world.wait_for_run_status(&task_agent.run_id, "cancelled")?;
    Ok(())
}

pub const RUN_CHECK_STEPS: &[StepDefinition<MainAgentWorld>] = &[
    StepDefinition {
        pattern: "a workflow is saved with the agents and order it chose",
        handler: check_design_saved,
    },
    StepDefinition {
        pattern: "Agon explains to the user what each agent does",
        handler: check_agents_explained,
    },
    StepDefinition {
        pattern: "{string} is saved to run on {string}",
        handler: check_step_runner,
    },
    StepDefinition {
        pattern: "a run of the workflow {string} starts in the project {string}",
        handler: check_workflow_started,
    },
    StepDefinition {
        pattern: "a run of {string} starts",
        handler: check_run_starts,
    },
    StepDefinition {
        pattern: "the run of {string} goes on",
        handler: check_run_goes_on,
    },
    StepDefinition {
        pattern: "the run of {string} stops",
        handler: check_run_stops,
    },
];
