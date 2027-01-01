use std::pin::pin;
use std::sync::Arc;

use thiserror::Error;
use tokio::task::{AbortHandle, JoinError, JoinSet};

use super::heartbeat::send_heartbeat;
use super::run_activity::{RunActivity, SleepPrevention};
use super::run_executor::{RunExecutor, RunOutcome};
use super::runner_configuration::{
    ConfigurationProblem, RunnerConfiguration, validate_configuration,
};
use super::runner_log::{
    log_claim_failure, log_heartbeat_failure, log_run_task_failure,
    log_sleep_prevention_unavailable,
};
use super::runner_server::RunnerServer;
use super::slots::{SlotCounter, SlotError};
use super::steady_interval::steady_interval;
use crate::tasks::features::run_task::send_heartbeat_removing_leftovers;
use crate::tasks::shared::{ClaimRequest, StepInWork};

#[derive(Default)]
struct ActiveRuns {
    outcomes: JoinSet<RunOutcome>,
    started_steps: Vec<(StepInWork, AbortHandle)>,
}

impl ActiveRuns {
    fn describe_claim(&mut self) -> ClaimRequest {
        self.started_steps
            .retain(|(_step, work)| !work.is_finished());

        let mut steps_in_work = Vec::new();
        for (step, _work) in &self.started_steps {
            steps_in_work.push(step.clone());
        }
        ClaimRequest { steps_in_work }
    }
}

#[derive(Debug, Error)]
pub enum RunnerError {
    #[error(transparent)]
    Configuration(#[from] ConfigurationProblem),
    #[error(transparent)]
    Slots(#[from] SlotError),
}

enum LoopWake {
    HeartbeatDue,
    ClaimDue,
    RunEnded(Result<RunOutcome, JoinError>),
}

pub async fn run_runner_loop<S: RunnerServer, E: RunExecutor>(
    server: Arc<S>,
    executor: Arc<E>,
    configuration: &RunnerConfiguration,
    shutdown: impl Future<Output = ()>,
) -> Result<(), RunnerError> {
    validate_configuration(configuration)?;
    let mut active_runs = ActiveRuns::default();
    let working = work_until_shutdown(
        server.as_ref(),
        &executor,
        configuration,
        &mut active_runs,
        shutdown,
    );
    let ending = working.await;

    active_runs.outcomes.shutdown().await;
    ending
}

async fn work_until_shutdown<S: RunnerServer, E: RunExecutor>(
    server: &S,
    executor: &Arc<E>,
    configuration: &RunnerConfiguration,
    active_runs: &mut ActiveRuns,
    shutdown: impl Future<Output = ()>,
) -> Result<(), RunnerError> {
    let intervals = &configuration.intervals;
    let mut heartbeat_timer = steady_interval(intervals.heartbeat);
    let mut claim_timer = steady_interval(intervals.claim);
    let mut activity = RunActivity::new(configuration.slot_capacity);
    let mut is_known_to_server = false;
    let mut shutdown = pin!(shutdown);

    loop {
        let turn = async {
            let wake = tokio::select! {
                _ = heartbeat_timer.tick() => LoopWake::HeartbeatDue,
                () = server.wait_for_login_check() => LoopWake::HeartbeatDue,
                _ = claim_timer.tick() => LoopWake::ClaimDue,
                Some(ended) = active_runs.outcomes.join_next() => {
                    LoopWake::RunEnded(ended)
                }
            };

            match wake {
                LoopWake::ClaimDue if is_known_to_server => {
                    claim_waiting_runs(
                        server,
                        executor,
                        &mut activity,
                        active_runs,
                    )
                    .await
                }
                LoopWake::HeartbeatDue | LoopWake::ClaimDue => {
                    let slots = activity.slots();
                    let was_heard = if active_runs.outcomes.is_empty() {
                        send_heartbeat_removing_leftovers(
                            server,
                            configuration,
                            slots,
                        )
                        .await
                    } else {
                        send_busy_heartbeat(server, configuration, slots).await
                    };
                    is_known_to_server |= was_heard;
                    heartbeat_timer.reset();
                    Ok(())
                }
                LoopWake::RunEnded(ended) => {
                    release_slot(&mut activity, &ended)
                }
            }
        };

        tokio::select! {
            biased;
            () = &mut shutdown => return Ok(()),
            worked = turn => worked?,
        }
    }
}

async fn send_busy_heartbeat<S: RunnerServer>(
    server: &S,
    configuration: &RunnerConfiguration,
    slots: SlotCounter,
) -> bool {
    let sending = send_heartbeat(server, configuration, slots, Vec::new());
    match sending.await {
        Ok(_forgotten_work) => true,
        Err(problem) => {
            log_heartbeat_failure(&problem);
            false
        }
    }
}

async fn claim_waiting_runs<S: RunnerServer, E: RunExecutor>(
    server: &S,
    executor: &Arc<E>,
    activity: &mut RunActivity,
    active_runs: &mut ActiveRuns,
) -> Result<(), RunnerError> {
    loop {
        let claim = active_runs.describe_claim();
        let response = match server.claim_next_run(&claim).await {
            Ok(response) => response,
            Err(problem) => {
                log_claim_failure(&problem);
                return Ok(());
            }
        };
        let Some(assignment) = response.assignment else {
            return Ok(());
        };

        activity.start_run();
        if let SleepPrevention::Unavailable(problem) =
            activity.sleep_prevention()
        {
            log_sleep_prevention_unavailable(problem);
        }

        let executor = Arc::clone(executor);
        let step = assignment.step_in_work();
        let work = active_runs
            .outcomes
            .spawn(async move { executor.execute(assignment).await });
        active_runs.started_steps.push((step, work));
    }
}

fn release_slot(
    activity: &mut RunActivity,
    ended: &Result<RunOutcome, JoinError>,
) -> Result<(), RunnerError> {
    if let Err(problem) = ended {
        log_run_task_failure(problem);
    }
    activity.finish_run()?;
    Ok(())
}
