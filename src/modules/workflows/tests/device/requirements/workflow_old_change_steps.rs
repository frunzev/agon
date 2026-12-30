use std::fs;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::error_description::describe;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::workflow_commit_steps::{
    check_told, find_work_folder, finish_first_round,
};
use crate::support::requirements::workflow_push_steps::describe_work;
use crate::support::requirements::workflows_world::WorkflowsWorld;

const LOOK_REQUEST: &str = "were never pushed: look at them first";

fn leave_open_file(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let agent_label = captured(captures, 0)?;
    let file_name = captured(captures, 1)?;
    let runner_name = captured(captures, 2)?;
    finish_first_round(world, &agent_label)?;
    let folder = find_work_folder(world, &agent_label, &runner_name)?;
    let file_text = describe_work(&agent_label);
    fs::write(folder.join(&file_name), file_text).map_err(describe)
}

fn check_told_to_look(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    check_told(world, captures, LOOK_REQUEST)
}

pub const OLD_CHANGE_STEPS: &[StepDefinition<WorkflowsWorld>] = &[
    StepDefinition {
        pattern: "{string} left the file {string} on {string} and never \
                  pushed it",
        handler: leave_open_file,
    },
    StepDefinition {
        pattern: "{string} is told to look at the changes that were never \
                  pushed",
        handler: check_told_to_look,
    },
];
