use std::pin::pin;
use std::sync::Arc;

use orchestration_api::work::{ClaimRequest, StepInWork};
use orchestration_hub::run_activity::{RunActivity, SleepPrevention};
use orchestration_hub::slots::{SlotCounter, SlotError};
use thiserror::Error;
use tokio::task::{AbortHandle, JoinError, JoinSet};

use crate::heartbeat::send_heartbeat;
use crate::leftover_cleanup::send_heartbeat_removing_leftovers;
use crate::run_executor::{RunExecutor, RunOutcome};
use crate::runner_configuration::{
    ConfigurationProblem, RunnerConfiguration, validate_configuration,
};
use crate::runner_log::{
    log_claim_failure, log_heartbeat_failure, log_run_task_failure,
    log_sleep_prevention_unavailable,
};
use crate::runner_server::RunnerServer;
use crate::steady_interval::steady_interval;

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
    let mut shutdown = pin!(shutdown);

    loop {
        let turn = async {
            let wake = tokio::select! {
                _ = heartbeat_timer.tick() => LoopWake::HeartbeatDue,
                _ = claim_timer.tick() => LoopWake::ClaimDue,
                Some(ended) = active_runs.outcomes.join_next() => {
                    LoopWake::RunEnded(ended)
                }
            };

            match wake {
                LoopWake::HeartbeatDue => {
                    let slots = activity.slots();
                    if active_runs.outcomes.is_empty() {
                        send_heartbeat_removing_leftovers(
                            server,
                            configuration,
                            slots,
                        )
                        .await;
                    } else {
                        send_busy_heartbeat(server, configuration, slots)
                            .await;
                    }
                    Ok(())
                }
                LoopWake::ClaimDue => {
                    claim_free_slots(
                        server,
                        executor,
                        &mut activity,
                        active_runs,
                    )
                    .await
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
) {
    let sending = send_heartbeat(server, configuration, slots, Vec::new());
    if let Err(problem) = sending.await {
        log_heartbeat_failure(&problem);
    }
}

async fn claim_free_slots<S: RunnerServer, E: RunExecutor>(
    server: &S,
    executor: &Arc<E>,
    activity: &mut RunActivity,
    active_runs: &mut ActiveRuns,
) -> Result<(), RunnerError> {
    while has_free_slot(activity.slots()) {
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

        activity.start_run()?;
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
    Ok(())
}

fn has_free_slot(slots: SlotCounter) -> bool {
    slots.busy_slots() < slots.capacity()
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
