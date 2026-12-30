use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::support::requirements::asked_workflows::{
    answer_question, create_asking_workflow, describe_question,
    find_open_question, read_run, read_step,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::runners_world::convert_label_to_step_name;
use crate::support::requirements::workflows_world::WorkflowsWorld;

const ASKING_STATUS: &str = "waiting_for_person";
const WAITING_STATUS: &str = "waiting";
const SKIPPED_STATUS: &str = "skipped";

fn ask_for_next_step(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let asking = describe_question(1, &captured(captures, 0)?);
    let mut steps = vec![asking.clone()];
    let mut connections = Vec::new();
    for position in [2, 3] {
        let next = describe_question(position, &captured(captures, position)?);
        connections.push(json!({
            "from": asking["id"],
            "to": next["id"],
            "condition": next["name"],
        }));
        steps.push(next);
    }
    let workflow_label = captured(captures, 1)?;
    create_asking_workflow(world, &workflow_label, &steps, &connections)
}

fn answer_once(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let question = find_open_question(world)?.ok_or("nothing is asked")?;
    let step_name = convert_label_to_step_name(&captured(captures, 0)?);
    if question["step_name"] != step_name {
        return Err(format!("the open question is {question}"));
    }
    let answer = convert_label_to_step_name(&captured(captures, 1)?);
    answer_question(world, &question, &answer)
}

fn check_statuses(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    expected_statuses: &[&str],
) -> Result<(), String> {
    let run = read_run(world, &captured(captures, 0)?)?;
    for (position, expected_status) in (1..).zip(expected_statuses) {
        let label = captured(captures, position)?;
        let status = &read_step(&run, &label)?["status"];
        if status != expected_status {
            return Err(format!("{label} is {status}"));
        }
    }
    Ok(())
}

fn check_waits_for_answer(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    check_statuses(world, captures, &[ASKING_STATUS])
}

fn check_not_started(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    check_statuses(world, captures, &[WAITING_STATUS, WAITING_STATUS])
}

fn check_goes_on(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    check_statuses(world, captures, &[ASKING_STATUS, SKIPPED_STATUS])
}

pub const ANSWER_STEPS: &[StepDefinition<WorkflowsWorld>] = &[
    StepDefinition {
        pattern: "the step {string} of the workflow {string} asks the user \
                  for {string} or {string}",
        handler: ask_for_next_step,
    },
    StepDefinition {
        pattern: "the user answers {string} with {string}",
        handler: answer_once,
    },
    StepDefinition {
        pattern: "the run of {string} waits for the answer to {string}",
        handler: check_waits_for_answer,
    },
    StepDefinition {
        pattern: "the run of {string} has not started {string} or {string}",
        handler: check_not_started,
    },
    StepDefinition {
        pattern: "the run of {string} goes on with {string} and skips \
                  {string}",
        handler: check_goes_on,
    },
];
