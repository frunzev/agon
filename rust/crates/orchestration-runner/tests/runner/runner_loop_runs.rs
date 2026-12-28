use std::collections::BTreeSet;
use std::panic::resume_unwind;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use orchestration_api::work::RunAssignment;
use orchestration_core::identifiers::RunId;
use orchestration_runner::run_executor::{RunExecutor, RunOutcome};
use orchestration_runner::runner_configuration::RunnerConfiguration;
use orchestration_runner::runner_loop::run_runner_loop;
use tokio::runtime::Builder;
use tokio::time::sleep;

use crate::assignments::claude_assignment;
use crate::fake_agent::{
    AgentFolders, local_configuration, prepare_agent_folders,
};
use crate::fake_server::FakeServer;
use crate::support::{TestResult, hold};

const RUN_DURATION: Duration = Duration::from_millis(30);
const SHUTDOWN_POLL: Duration = Duration::from_millis(1);
const FIRST_RUN_NUMBER: u128 = 0x7000;

#[derive(Debug, Default)]
pub struct CountingExecutor {
    crashing_run_ids: BTreeSet<RunId>,
    currently_active: AtomicUsize,
    peak_active: AtomicUsize,
    ended_run_count: AtomicUsize,
    executed_run_ids: Mutex<Vec<RunId>>,
}

struct ActiveRun<'executor> {
    executor: &'executor CountingExecutor,
}

impl<'executor> ActiveRun<'executor> {
    fn begin(executor: &'executor CountingExecutor) -> Self {
        let now_active =
            executor.currently_active.fetch_add(1, Ordering::SeqCst) + 1;
        executor.peak_active.fetch_max(now_active, Ordering::SeqCst);
        Self { executor }
    }
}

impl Drop for ActiveRun<'_> {
    fn drop(&mut self) {
        self.executor
            .currently_active
            .fetch_sub(1, Ordering::SeqCst);
        self.executor.ended_run_count.fetch_add(1, Ordering::SeqCst);
    }
}

impl RunExecutor for CountingExecutor {
    async fn execute(&self, assignment: RunAssignment) -> RunOutcome {
        let run_id = assignment.run.id;
        let _active_run = ActiveRun::begin(self);
        sleep(RUN_DURATION).await;
        if self.crashing_run_ids.contains(&run_id) {
            resume_unwind(Box::new(run_id));
        }
        hold(&self.executed_run_ids).push(run_id);
        RunOutcome::Finished
    }
}

impl CountingExecutor {
    pub fn crashing_on(crashing_run_ids: BTreeSet<RunId>) -> Self {
        Self {
            crashing_run_ids,
            ..Self::default()
        }
    }

    fn executed_count(&self) -> usize {
        hold(&self.executed_run_ids).len()
    }
}

#[derive(Clone, Copy, Debug)]
pub enum StopCondition {
    EndedRunCount(usize),
    ExecutedRunCount(usize),
    FirstRunStarted,
    FirstHeartbeatSent,
    QueueEmptied,
}

fn is_condition_met(
    condition: StopCondition,
    executor: &CountingExecutor,
    server: &FakeServer,
) -> bool {
    match condition {
        StopCondition::EndedRunCount(count) => {
            executor.ended_run_count.load(Ordering::SeqCst) >= count
        }
        StopCondition::ExecutedRunCount(count) => {
            executor.executed_count() >= count
        }
        StopCondition::FirstRunStarted => {
            executor.currently_active.load(Ordering::SeqCst) > 0
        }
        StopCondition::FirstHeartbeatSent => !server.heartbeats().is_empty(),
        StopCondition::QueueEmptied => server.queued_count() == 0,
    }
}

pub struct LoopResult {
    pub executed_run_ids: Vec<RunId>,
    pub left_active: usize,
    pub peak_active: usize,
    pub server: Arc<FakeServer>,
}

pub struct QueuedRuns {
    pub folders: AgentFolders,
    pub configuration: RunnerConfiguration,
    pub assignments: Vec<RunAssignment>,
    pub run_ids: Vec<RunId>,
}

pub fn prepare_queued_runs(
    slot_capacity: u32,
    queued_count: usize,
) -> TestResult<QueuedRuns> {
    let folders = prepare_agent_folders()?;
    let configuration = local_configuration(&folders, slot_capacity)?;
    let assignments = queued_assignments(queued_count)?;
    let run_ids = list_run_ids(&assignments);
    Ok(QueuedRuns {
        folders,
        configuration,
        assignments,
        run_ids,
    })
}

pub fn queued_assignments(count: usize) -> TestResult<Vec<RunAssignment>> {
    let mut assignments = Vec::new();
    for offset in 0..count {
        let number = FIRST_RUN_NUMBER + u128::try_from(offset)?;
        assignments.push(claude_assignment(number, "Queued work")?);
    }
    Ok(assignments)
}

pub fn list_run_ids(assignments: &[RunAssignment]) -> Vec<RunId> {
    assignments
        .iter()
        .map(|assignment| assignment.run.id)
        .collect()
}

pub fn run_loop_until(
    configuration: &RunnerConfiguration,
    assignments: Vec<RunAssignment>,
    condition: StopCondition,
) -> TestResult<LoopResult> {
    let server = FakeServer::with_queue(assignments);
    let executor = CountingExecutor::default();
    run_loop_with(configuration, server, executor, condition)
}

pub fn run_loop_with(
    configuration: &RunnerConfiguration,
    server: FakeServer,
    executor: CountingExecutor,
    condition: StopCondition,
) -> TestResult<LoopResult> {
    let runtime = Builder::new_current_thread()
        .enable_time()
        .start_paused(true)
        .build()?;
    let server = Arc::new(server);
    let executor = Arc::new(executor);
    let watched_executor = Arc::clone(&executor);
    let watched_server = Arc::clone(&server);
    let shutdown = async move {
        while !is_condition_met(condition, &watched_executor, &watched_server)
        {
            sleep(SHUTDOWN_POLL).await;
        }
    };

    runtime.block_on(run_runner_loop(
        Arc::clone(&server),
        Arc::clone(&executor),
        configuration,
        shutdown,
    ))?;
    let mut executed_run_ids = hold(&executor.executed_run_ids).clone();
    executed_run_ids.sort();
    Ok(LoopResult {
        executed_run_ids,
        left_active: executor.currently_active.load(Ordering::SeqCst),
        peak_active: executor.peak_active.load(Ordering::SeqCst),
        server,
    })
}
