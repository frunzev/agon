use crate::agent_catalog::check_agent_choice;
use crate::agent_choice::read_step_choice;
use crate::workflow::{StepKind, WorkflowAgent};
use crate::workflow_graph::WorkflowProblem;

pub(crate) fn validate_step_agent_choices(
    steps: &[WorkflowAgent],
) -> Result<(), WorkflowProblem> {
    for step in steps {
        validate_step_agent_choice(step)?;
    }
    Ok(())
}

fn validate_step_agent_choice(
    step: &WorkflowAgent,
) -> Result<(), WorkflowProblem> {
    let has_options = step.model.is_some()
        || step.effort.is_some()
        || step.subscription.is_some();
    if !has_options {
        return Ok(());
    }
    let choice = read_step_choice(step)
        .filter(|_choice| step.step_kind == StepKind::Agent);
    let Some(choice) = choice else {
        return Err(WorkflowProblem::ChoiceWithoutAgent {
            step_name: step.name.clone(),
        });
    };
    check_agent_choice(&choice).map_err(|problem| {
        WorkflowProblem::InvalidAgentChoice {
            step_name: step.name.clone(),
            problem,
        }
    })
}
