use agon_modules::tasks::{
    Run, RunStep, StepStatus, apply_step_status, is_run_finished,
};
use chrono::{DateTime, Utc};
use proptest::option;
use proptest::prelude::*;

use crate::support::business_rules::entity_strategies::{
    device_identifier, ordinary_timestamp,
};
use crate::support::business_rules::run_fixtures::run_with_steps;
use crate::support::business_rules::workflow_strategies::run_steps;

pub const FINAL_STEP_STATUSES: [StepStatus; 3] =
    [StepStatus::Done, StepStatus::Failed, StepStatus::Skipped];
pub const OPEN_STEP_STATUSES: [StepStatus; 4] = [
    StepStatus::Waiting,
    StepStatus::Running,
    StepStatus::WaitingForApproval,
    StepStatus::WaitingForPerson,
];

pub fn unfinished_run() -> impl Strategy<Value = Run> {
    run_steps()
        .prop_map(run_with_steps)
        .prop_filter("unfinished with steps", |run| {
            !run.steps.is_empty() && !is_run_finished(run.status)
        })
}

pub fn chosen_step_name(run: &Run, choice: prop::sample::Index) -> String {
    let index = choice.index(run.steps.len());
    run.steps[index].name.clone()
}

pub fn with_chosen_step(
    runs: impl Strategy<Value = Run>,
) -> impl Strategy<Value = (Run, String)> {
    (runs, any::<prop::sample::Index>()).prop_map(|(run, choice)| {
        let step_name = chosen_step_name(&run, choice);
        (run, step_name)
    })
}

pub fn change_known_step(
    run: &Run,
    step_name: &str,
    status: StepStatus,
    at: DateTime<Utc>,
) -> Result<Run, TestCaseError> {
    apply_step_status(run, step_name, status, at)
        .map_err(|problem| TestCaseError::fail(problem.to_string()))
}

pub fn fail_known_step(
    run: &Run,
    step_name: &str,
    at: DateTime<Utc>,
) -> Result<Run, TestCaseError> {
    change_known_step(run, step_name, StepStatus::Failed, at)
}

pub fn pair_bystander_steps(
    before: &Run,
    after: &Run,
    changed_step_name: &str,
) -> Vec<(RunStep, RunStep)> {
    let mut pairs = Vec::new();
    for (old_step, new_step) in before.steps.iter().zip(&after.steps) {
        if old_step.name != changed_step_name {
            pairs.push((old_step.clone(), new_step.clone()));
        }
    }
    pairs
}

pub fn list_failure_bystanders(
    run: &Run,
    step_name: &str,
    at: DateTime<Utc>,
) -> Result<Vec<(RunStep, RunStep)>, TestCaseError> {
    let failed = fail_known_step(run, step_name, at)?;
    Ok(pair_bystander_steps(run, &failed, step_name))
}

pub fn recorded_step() -> impl Strategy<Value = RunStep> {
    (
        option::of(device_identifier()),
        option::of(any::<String>()),
        option::of(any::<String>()),
        option::of(any::<String>()),
        option::of(ordinary_timestamp()),
    )
        .prop_map(|(runner, result, outcome, loop_source, started_at)| {
            RunStep {
                name: "review".to_owned(),
                agent_id: None,
                runner,
                status: StepStatus::Waiting,
                started_at,
                finished_at: None,
                result,
                outcome,
                loop_source,
                earlier_rounds: Vec::new(),
                question: None,
                slash_commands: Vec::new(),
                is_outdated: false,
            }
        })
}

pub fn apply_to_single_step(
    step: &RunStep,
    status: StepStatus,
    at: DateTime<Utc>,
) -> Option<RunStep> {
    let run = run_with_steps(vec![step.clone()]);
    let changed = apply_step_status(&run, &step.name, status, at).ok()?;
    changed.steps.into_iter().next()
}
