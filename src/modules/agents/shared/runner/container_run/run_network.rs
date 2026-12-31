use std::io::Error;
use std::path::{Path, PathBuf};

use agon_shared::ids::generate_uuid;
use tokio::task::JoinSet;

use super::engine_commands::run_engine_command;
use super::kept_logins::{keep_renewed_account, remove_home};
use super::network_claim::NetworkClaim;
use super::network_removals::NetworkRemovals;
use crate::agents::shared::{
    AgentSandbox, SandboxKind, describe_container_removal,
    describe_network_creations, describe_network_removal,
    describe_network_search, describe_run_search,
};
use crate::tasks::{
    RunnerConfiguration, log_login_not_renewed, log_network_removal_failure,
};

const NAME_START: &str = "agents-orchestration";

#[derive(Debug)]
pub struct RunNetwork {
    pub(crate) name: String,
    sandbox: AgentSandbox,
    removals: NetworkRemovals,
    _claim: NetworkClaim,
}

impl RunNetwork {
    pub(crate) async fn create(
        sandbox: &AgentSandbox,
        runner_data: &Path,
        removals: &NetworkRemovals,
    ) -> Result<Self, Error> {
        let engine = sandbox.container.engine;
        let name = format!("{NAME_START}-{}", generate_uuid());
        let claim = NetworkClaim::take(runner_data, &name)?;
        let mut refusal = String::new();
        for creation in describe_network_creations(engine, &name, runner_data)
        {
            match run_engine_command(sandbox, &creation).await {
                Ok(_network_id) => {
                    return Ok(Self {
                        name,
                        sandbox: sandbox.clone(),
                        removals: removals.clone(),
                        _claim: claim,
                    });
                }
                Err(problem) => refusal = problem.to_string(),
            }
        }
        Err(Error::other(refusal))
    }
}

impl Drop for RunNetwork {
    fn drop(&mut self) {
        let sandbox = self.sandbox.clone();
        let name = self.name.clone();
        self.removals.begin(async move {
            report_failed_removal(remove_containers(&sandbox, &name).await);
            let keeping = keep_renewed_account(&sandbox, &name).await;
            if let Err(problem) = keeping {
                log_login_not_renewed(&problem);
            }
            report_failed_removal(remove_network(&sandbox, &name).await);
        });
    }
}

pub async fn remove_leftover_networks(configuration: RunnerConfiguration) {
    let runner_data = configuration.hidden_folders.runner_data;
    for sandbox in configuration.sandboxes {
        if sandbox.kind == SandboxKind::Container {
            let removal =
                remove_unclaimed_networks(&sandbox, &runner_data).await;
            report_failed_removal(removal);
        }
    }
}

async fn remove_unclaimed_networks(
    sandbox: &AgentSandbox,
    runner_data: &Path,
) -> Result<(), Error> {
    let search =
        describe_network_search(sandbox.container.engine, runner_data);
    let found_networks = run_engine_command(sandbox, &search).await?;
    let mut removals = JoinSet::new();
    for network in found_networks.lines() {
        removals.spawn(remove_unclaimed_network(
            sandbox.clone(),
            runner_data.to_path_buf(),
            network.to_owned(),
        ));
    }
    for removal in removals.join_all().await {
        report_failed_removal(removal);
    }
    Ok(())
}

async fn remove_unclaimed_network(
    sandbox: AgentSandbox,
    runner_data: PathBuf,
    network: String,
) -> Result<(), Error> {
    let _claim = NetworkClaim::take(&runner_data, &network)?;
    remove_network(&sandbox, &network).await
}

fn report_failed_removal(removal: Result<(), Error>) {
    if let Err(problem) = removal {
        log_network_removal_failure(&problem);
    }
}

async fn remove_containers(
    sandbox: &AgentSandbox,
    network: &str,
) -> Result<(), Error> {
    let engine = sandbox.container.engine;
    let search = describe_run_search(engine, network);
    let found_containers = run_engine_command(sandbox, &search).await?;
    let containers: Vec<&str> = found_containers.lines().collect();
    if !containers.is_empty() {
        let removal = describe_container_removal(engine, &containers);
        run_engine_command(sandbox, &removal).await?;
    }
    Ok(())
}

async fn remove_network(
    sandbox: &AgentSandbox,
    network: &str,
) -> Result<(), Error> {
    remove_containers(sandbox, network).await?;
    remove_home(sandbox, network).await?;
    let engine = sandbox.container.engine;
    let removal = describe_network_removal(engine, network);
    run_engine_command(sandbox, &removal).await?;
    Ok(())
}
