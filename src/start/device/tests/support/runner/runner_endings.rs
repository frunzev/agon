use std::sync::Arc;
use std::time::Duration;

use agon_modules::tasks::{RunEvent, StepStatus, run_runner};
use tokio::runtime::Runtime;
use tokio::time::{sleep, timeout};

use crate::support::runner::claude_runs::ClaudeScenario;
use crate::support::runner::event_queries::step_statuses;
use crate::support::runner::fake_server::FakeServer;
use crate::support::runner::support::TestResult;

pub const WORK_ON: &str = "sleep 30";
const WORK_POLL: Duration = Duration::from_millis(10);
const END_LIMIT: Duration = Duration::from_secs(15);
const RUNS_LIMIT: Duration = Duration::from_secs(60);

pub fn end_runner_at_work(
    scenario: &ClaudeScenario,
    is_at_work: impl Fn() -> bool,
    settling_time: Duration,
) -> TestResult<()> {
    let assignment = scenario.assignment.clone();
    let server = Arc::new(FakeServer::with_queue(vec![assignment]));
    let shutdown = async {
        while !is_at_work() {
            sleep(WORK_POLL).await;
        }
        sleep(settling_time).await;
    };
    run_until(server, scenario, shutdown, END_LIMIT)
}

pub fn end_runner_after_runs(
    scenario: &ClaudeScenario,
    run_count: usize,
) -> TestResult<()> {
    let assignment = scenario.assignment.clone();
    let run_id = assignment.run.id;
    let assignments = vec![assignment; run_count];
    let server = Arc::new(FakeServer::with_queue(assignments));
    let shutdown = async {
        while count_done_steps(&server.events_of(run_id)) < run_count {
            sleep(WORK_POLL).await;
        }
    };
    run_until(Arc::clone(&server), scenario, shutdown, RUNS_LIMIT)
}

fn run_until(
    server: Arc<FakeServer>,
    scenario: &ClaudeScenario,
    shutdown: impl Future<Output = ()>,
    limit: Duration,
) -> TestResult<()> {
    let running = run_runner(server, &scenario.configuration, shutdown);
    let runtime = Runtime::new()?;
    runtime.block_on(async { timeout(limit, running).await })??;
    Ok(())
}

fn count_done_steps(events: &[RunEvent]) -> usize {
    let mut done_count = 0;
    for (_step_name, status) in step_statuses(events) {
        if status == StepStatus::Done {
            done_count += 1;
        }
    }
    done_count
}
