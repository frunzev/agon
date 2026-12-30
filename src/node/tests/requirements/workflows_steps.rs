use orchestration_requirements::requirement_files::load_requirement_feature;
use orchestration_requirements::scenario_running::{
    StepDefinition, run_tagged_scenarios,
};

use crate::bound_features::SERVER_TAG;
use crate::fleet_text::describe;
use crate::machine_communication_steps::join_step_tables;
use crate::workflow_answer_steps::ANSWER_STEPS;
use crate::workflow_availability_steps::AVAILABILITY_STEPS;
use crate::workflow_commit_steps::COMMIT_STEPS;
use crate::workflow_creation_steps::CREATION_STEPS;
use crate::workflow_deletion_steps::DELETION_STEPS;
use crate::workflow_message_steps::MESSAGE_STEPS;
use crate::workflow_old_change_steps::OLD_CHANGE_STEPS;
use crate::workflow_push_steps::PUSH_STEPS;
use crate::workflow_result_steps::RESULT_STEPS;
use crate::workflow_round_steps::ROUND_STEPS;
use crate::workflow_runner_steps::RUNNER_CHOICE_STEPS;
use crate::workflow_shown_steps::SHOWN_WORKFLOW_STEPS;
use crate::workflow_time_steps::TIME_STEPS;
use crate::workflow_version_steps::VERSION_STEPS;
use crate::workflows_world::WorkflowsWorld;

pub const WORKFLOWS_FEATURE: &str = "workflows.feature";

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
        COMMIT_STEPS,
        OLD_CHANGE_STEPS,
        PUSH_STEPS,
        MESSAGE_STEPS,
    ])
}

#[test]
fn workflows_server_scenarios_pass() -> Result<(), String> {
    let feature =
        load_requirement_feature(WORKFLOWS_FEATURE).map_err(describe)?;
    let steps = list_workflow_steps();
    run_tagged_scenarios(&feature, SERVER_TAG, &steps, WorkflowsWorld::default)
        .map_err(describe)
}
