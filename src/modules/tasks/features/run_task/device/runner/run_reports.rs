use agon_shared::content::hide_secrets;
use agon_shared::ids::RunId;

use super::run_events::{post_run_events, step_status_changed};
use super::runner_log::log_report_failure;
use super::runner_server::RunnerServer;
use crate::tasks::shared::{RunEvent, RunFailure, StepStatus};

const RETRY_RUNS_ON_SAME_RUNNER: bool = true;

pub async fn report_step_failure<S: RunnerServer>(
    server: &S,
    run_id: RunId,
    failed_step: &str,
    reason: &str,
) {
    let events = vec![
        step_status_changed(failed_step, StepStatus::Failed),
        RunEvent::Failed {
            failure: RunFailure {
                step_name: failed_step.to_string(),
                runner: None,
                reason: hide_secrets(reason),
                retry_runs_on_same_runner: RETRY_RUNS_ON_SAME_RUNNER,
            },
        },
    ];

    if let Err(problem) = post_run_events(server, run_id, events).await {
        log_report_failure(run_id, &problem);
    }
}
