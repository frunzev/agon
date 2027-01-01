use orchestration_requirements::scenario_running::{
    StepDefinition, run_tagged_scenarios,
};

use super::workflow_availability_steps::AVAILABILITY_STEPS;
use super::workflow_creation_steps::CREATION_STEPS;
use super::workflow_deletion_steps::DELETION_STEPS;
use super::workflow_old_change_steps::OLD_CHANGE_STEPS;
use super::workflow_shown_steps::SHOWN_WORKFLOW_STEPS;
use super::workflow_version_steps::VERSION_STEPS;
use crate::support::error_description::describe;
use crate::support::requirements::bound_features::SERVER_TAG;
pub use crate::support::requirements::bound_features::WORKFLOWS_FEATURE;
use crate::support::requirements::bound_features::load_bound_rules;
use crate::support::requirements::machine_communication_steps::join_step_tables;
use crate::support::requirements::workflow_addressed_steps::ADDRESSED_STEPS;
use crate::support::requirements::workflow_answer_steps::ANSWER_STEPS;
use crate::support::requirements::workflow_commit_steps::COMMIT_STEPS;
use crate::support::requirements::workflow_message_steps::MESSAGE_STEPS;
use crate::support::requirements::workflow_push_steps::PUSH_STEPS;
use crate::support::requirements::workflow_result_steps::RESULT_STEPS;
use crate::support::requirements::workflow_round_steps::ROUND_STEPS;
use crate::support::requirements::workflow_runner_steps::RUNNER_CHOICE_STEPS;
use crate::support::requirements::workflow_sent_back_steps::SENT_BACK_STEPS;
use crate::support::requirements::workflow_time_steps::TIME_STEPS;
use crate::support::requirements::workflows_world::WorkflowsWorld;

pub fn list_workflow_steps() -> Vec<StepDefinition<WorkflowsWorld>> {
    join_step_tables(&[
        CREATION_STEPS,
        AVAILABILITY_STEPS,
        RUNNER_CHOICE_STEPS,
        RESULT_STEPS,
        TIME_STEPS,
        VERSION_STEPS,
        SHOWN_WORKFLOW_STEPS,
        DELETION_STEPS,
        ANSWER_STEPS,
        ROUND_STEPS,
        SENT_BACK_STEPS,
        COMMIT_STEPS,
        OLD_CHANGE_STEPS,
        PUSH_STEPS,
        MESSAGE_STEPS,
        ADDRESSED_STEPS,
    ])
}

#[test]
fn workflows_server_scenarios_pass() -> Result<(), String> {
    let feature = load_bound_rules(WORKFLOWS_FEATURE)?;
    let steps = list_workflow_steps();
    run_tagged_scenarios(&feature, SERVER_TAG, &steps, WorkflowsWorld::default)
        .map_err(describe)
}
