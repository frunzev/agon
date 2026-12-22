use crate::run::{Run, RunStep};
use crate::run_lifecycle::{RunProblem, require_changeable_step};

pub fn record_step_result(
    run: &Run,
    step_name: &str,
    result: &str,
    outcome: Option<&str>,
) -> Result<Run, RunProblem> {
    require_changeable_step(run, step_name)?;

    let mut recorded_steps = Vec::new();
    for step in &run.steps {
        if step.name == step_name {
            recorded_steps.push(RunStep {
                result: Some(result.to_owned()),
                outcome: outcome.map(str::to_owned),
                ..step.clone()
            });
        } else {
            recorded_steps.push(step.clone());
        }
    }
    Ok(Run {
        steps: recorded_steps,
        ..run.clone()
    })
}
