use std::io::Error;
use std::sync::Arc;
use std::time::Duration;

use tokio::runtime::Builder;
use tokio::time::timeout;

use super::runner_configuration::RunnerConfiguration;
use super::runner_log::log_machine_removal_failure;
use super::runner_loop::{RunnerError, run_runner_loop};
use super::runner_server::RunnerServer;
use crate::agents::{SandboxKind, remove_leftover_machines, stop_engine};
use crate::projects::GitBranchPusher;
use crate::tasks::features::run_task::AgentRunExecutor;

pub async fn run_runner<S: RunnerServer>(
    server: Arc<S>,
    configuration: &RunnerConfiguration,
    shutdown: impl Future<Output = ()>,
) -> Result<(), RunnerError> {
    let pusher = GitBranchPusher;
    let executor =
        AgentRunExecutor::new(Arc::clone(&server), pusher, configuration)?;
    let machine_removals = executor.machine_removals();
    let executor = Arc::new(executor);
    tokio::spawn(remove_leftovers(configuration.clone()));
    let ending =
        run_runner_loop(server, executor, configuration, shutdown).await;
    machine_removals.wait_until_done().await;
    ending
}

pub fn close_sandboxes(configuration: &RunnerConfiguration, limit: Duration) {
    if let Err(problem) = remove_in_time(configuration, limit) {
        log_machine_removal_failure(&problem);
    }
}

fn remove_in_time(
    configuration: &RunnerConfiguration,
    limit: Duration,
) -> Result<(), Error> {
    let runtime = Builder::new_current_thread().enable_all().build()?;
    runtime.block_on(async {
        let removal = remove_leftovers(configuration.clone());
        let removal = timeout(limit, removal).await;
        for sandbox in &configuration.sandboxes {
            if sandbox.kind == SandboxKind::Container {
                timeout(limit, stop_engine(&sandbox.engine)).await??;
            }
        }
        removal?;
        Ok(())
    })
}

async fn remove_leftovers(configuration: RunnerConfiguration) {
    for sandbox in &configuration.sandboxes {
        if sandbox.kind == SandboxKind::Container {
            remove_leftover_machines(&sandbox.engine).await;
        }
    }
}
