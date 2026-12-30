use std::sync::Arc;

use agon_modules::tasks::{RunAssignment, RunOutcome, RunnerConfiguration};
use tokio::runtime::Runtime;

use crate::support::runner::executor_support::execute_with_git_pusher;
use crate::support::runner::fake_server::FakeServer;
use crate::support::runner::support::TestResult;

pub struct QuietRun {
    pub server: Arc<FakeServer>,
    pub outcome: RunOutcome,
}

pub fn execute_on_quiet_server(
    configuration: &RunnerConfiguration,
    assignment: RunAssignment,
) -> TestResult<QuietRun> {
    let server = FakeServer::with_queue(Vec::new());
    execute_on_server(server, configuration, assignment)
}

pub fn execute_on_server(
    server: FakeServer,
    configuration: &RunnerConfiguration,
    assignment: RunAssignment,
) -> TestResult<QuietRun> {
    let server = Arc::new(server);
    let runtime = Runtime::new()?;

    let outcome = runtime.block_on(execute_with_git_pusher(
        &server,
        configuration,
        assignment,
    ))?;
    Ok(QuietRun { server, outcome })
}
