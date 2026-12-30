use agon_modules::tasks::{Run, RunProblem, Task, create_run};
use agon_modules::workflows::Workflow;
use agon_shared::ids::WorkflowId;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::support::business_rules::run_fixtures::{
    RUN_NUMBER, run_identifier, starter,
};

pub fn create_test_run(
    task: &Task,
    workflow: Option<&Workflow>,
    started_at: DateTime<Utc>,
) -> Result<Run, RunProblem> {
    create_run(
        task,
        workflow,
        RUN_NUMBER,
        run_identifier(),
        starter(),
        started_at,
    )
}

pub fn workflow_id_from(number: u128) -> WorkflowId {
    WorkflowId(Uuid::from_u128(number))
}
