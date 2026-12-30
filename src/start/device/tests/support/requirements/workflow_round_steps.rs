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

const FREE_ANSWER: &str = "written";
const SENT_BACK_ANSWER: &str = "changes";
const MOST_ANSWERS: usize = 30;

pub fn allow_sending_back(
    world: &mut WorkflowsWorld,
    workflow_label: &str,
    [source_label, target_label]: [&str; 2],
    round_limit: u64,
) -> Result<(), String> {
    let target = describe_question(1, target_label);
    let source = describe_question(2, source_label);
    let connections = [
        json!({ "from": target["id"], "to": source["id"] }),
        json!({
            "from": source["id"],
            "to": target["id"],
            "condition": SENT_BACK_ANSWER,
            "round_limit": round_limit,
        }),
    ];
    let steps = [target, source];
    create_asking_workflow(world, workflow_label, &steps, &connections)
}

fn create_with_round_limit(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let source_label = captured(captures, 0)?;
    let workflow_label = captured(captures, 1)?;
    let target_label = captured(captures, 2)?;
    let round_limit = captures.numbers.first().ok_or("no limit is given")?;
    allow_sending_back(
        world,
        &workflow_label,
        [&source_label, &target_label],
        *round_limit,
    )
}

pub fn send_back_every_time(
    world: &mut WorkflowsWorld,
    source_label: &str,
) -> Result<(), String> {
    let source_name = convert_label_to_step_name(source_label);
    for _ in 0..MOST_ANSWERS {
        let Some(question) = find_open_question(world)? else {
            return Ok(());
        };
        let answer = if question["step_name"] == source_name {
            SENT_BACK_ANSWER
        } else {
            FREE_ANSWER
        };
        answer_question(world, &question, answer)?;
    }
    Err(format!("the run still asks after {MOST_ANSWERS} answers"))
}

fn send_back(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    send_back_every_time(world, &captured(captures, 0)?)
}

pub fn count_rounds(
    world: &mut WorkflowsWorld,
    workflow_label: &str,
    step_label: &str,
) -> Result<u64, String> {
    let run = read_run(world, workflow_label)?;
    let earlier_rounds = read_step(&run, step_label)?["earlier_rounds"]
        .as_array()
        .map_or(0, Vec::len);
    Ok(earlier_rounds as u64 + 1)
}

fn check_round_count(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let workflow_label = captured(captures, 0)?;
    let step_label = captured(captures, 1)?;
    let round_count = count_rounds(world, &workflow_label, &step_label)?;
    if captures.numbers != [round_count] {
        return Err(format!("{step_label} was done {round_count} times"));
    }
    Ok(())
}

fn check_run_says(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let run = read_run(world, &captured(captures, 0)?)?;
    let expected_text = json!(captured(captures, 1)?);
    let notes = run["notes"].as_array().cloned().unwrap_or_default();
    if !notes.iter().any(|note| note["text"] == expected_text) {
        return Err(format!("the run says {notes:?}"));
    }
    Ok(())
}

pub const ROUND_STEPS: &[StepDefinition<WorkflowsWorld>] = &[
    StepDefinition {
        pattern: "{string} of the workflow {string} may send {string} back \
                  {int} times",
        handler: create_with_round_limit,
    },
    StepDefinition {
        pattern: "{string} sends {string} back every time",
        handler: send_back,
    },
    StepDefinition {
        pattern: "the run of {string} did {string} {int} times",
        handler: check_round_count,
    },
    StepDefinition {
        pattern: "the run of {string} says {string}",
        handler: check_run_says,
    },
];
