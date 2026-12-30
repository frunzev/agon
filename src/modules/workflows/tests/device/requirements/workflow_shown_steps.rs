use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::device::requirements::workflow_version_steps::read_saved_view;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::workflows_world::WorkflowsWorld;
use crate::support::shown_workflows::describe_shown_signing;

const LOOK_AGAIN: &str = "look at it again before you decide";

fn look_at_workflow(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let view = read_saved_view(world, &captured(captures, 0)?)?;
    world.shown_workflow = Some(view);
    Ok(())
}

fn sign_as_it_was_shown(
    world: &mut WorkflowsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let shown = world.shown_workflow.take().ok_or("nothing was shown")?;
    let outcome = world.fleet()?.run(&describe_shown_signing(&shown));
    world.signing_outcome = Some(outcome);
    Ok(())
}

fn check_told_to_look_again(
    world: &mut WorkflowsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    match &world.signing_outcome {
        Some(Err(refusal)) if refusal.contains(LOOK_AGAIN) => Ok(()),
        outcome => Err(format!("the signing ended as {outcome:?}")),
    }
}

pub const SHOWN_WORKFLOW_STEPS: &[StepDefinition<WorkflowsWorld>] = &[
    StepDefinition {
        pattern: "the user looks at the workflow {string}",
        handler: look_at_workflow,
    },
    StepDefinition {
        pattern: "the user signs the workflow as it was shown",
        handler: sign_as_it_was_shown,
    },
    StepDefinition {
        pattern: "the user is told to look at the workflow again",
        handler: check_told_to_look_again,
    },
];
