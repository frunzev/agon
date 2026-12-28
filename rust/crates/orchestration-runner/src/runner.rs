use std::io::Error;
use std::sync::Arc;
use std::time::Duration;

use tokio::runtime::Builder;
use tokio::time::timeout;

use crate::agent_run_executor::AgentRunExecutor;
use crate::branch_pusher::GitBranchPusher;
use crate::run_network::remove_leftover_networks;
use crate::runner_configuration::RunnerConfiguration;
use crate::runner_log::log_network_removal_failure;
use crate::runner_loop::{RunnerError, run_runner_loop};
use crate::runner_server::RunnerServer;

pub async fn run_runner<S: RunnerServer>(
    server: Arc<S>,
    configuration: &RunnerConfiguration,
    shutdown: impl Future<Output = ()>,
) -> Result<(), RunnerError> {
    let pusher = GitBranchPusher;
    let executor =
        AgentRunExecutor::new(Arc::clone(&server), pusher, configuration)?;
    let network_removals = executor.network_removals();
    let executor = Arc::new(executor);
    tokio::spawn(remove_leftover_networks(configuration.clone()));
    let ending =
        run_runner_loop(server, executor, configuration, shutdown).await;
    network_removals.wait_until_done().await;
    ending
}

pub fn remove_left_containers(
    configuration: RunnerConfiguration,
    limit: Duration,
) {
    if let Err(problem) = remove_in_time(configuration, limit) {
        log_network_removal_failure(&problem);
    }
}

fn remove_in_time(
    configuration: RunnerConfiguration,
    limit: Duration,
) -> Result<(), Error> {
    let runtime = Builder::new_current_thread().enable_all().build()?;
    let removing = remove_leftover_networks(configuration);
    runtime.block_on(async { timeout(limit, removing).await })?;
    Ok(())
}
