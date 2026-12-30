use std::time::Duration;

use super::runner_log::log_cancellation_check_failure;
use super::runner_server::RunnerServer;
use super::steady_interval::steady_interval;
use crate::tasks::shared::StepInWork;

pub async fn wait_until_cancelled<S: RunnerServer>(
    server: &S,
    step: &StepInWork,
    check_interval: Duration,
) {
    let mut timer = steady_interval(check_interval);
    loop {
        timer.tick().await;
        match server.is_step_taken_back(step).await {
            Ok(true) => return,
            Ok(false) => {}
            Err(problem) => {
                log_cancellation_check_failure(step.run_id, &problem);
            }
        }
    }
}
