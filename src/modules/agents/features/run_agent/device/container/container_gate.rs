use std::io::Error;
use std::path::Path;

use tokio::process::Child;

use super::engine_commands::{run_engine_command, start_gate_container};
use super::network_removals::NetworkRemovals;
use super::run_network::RunNetwork;
use crate::agents::shared::{
    AgentSandbox, ContainerNetwork, SandboxKind, describe_gate_connection,
    describe_gate_start,
};
use crate::tasks::RunError;

#[derive(Debug)]
pub struct ContainerGate {
    _process: Child,
    _network: RunNetwork,
}

pub async fn limit_container_network(
    sandbox: AgentSandbox,
    runner_data: &Path,
    removals: &NetworkRemovals,
) -> Result<(AgentSandbox, Option<ContainerGate>), RunError> {
    if sandbox.kind != SandboxKind::Container {
        return Ok((sandbox, None));
    }

    let (network, gate) = open_container_gate(&sandbox, runner_data, removals)
        .await
        .map_err(RunError::NetworkNotLimited)?;
    Ok((AgentSandbox { network, ..sandbox }, Some(gate)))
}

async fn open_container_gate(
    sandbox: &AgentSandbox,
    runner_data: &Path,
    removals: &NetworkRemovals,
) -> Result<(ContainerNetwork, ContainerGate), Error> {
    let run_network =
        RunNetwork::create(sandbox, runner_data, removals).await?;
    let name = run_network.name.clone();
    let start =
        describe_gate_start(&sandbox.container, &name, &sandbox.allowed_hosts);
    let (process, gate) = start_gate_container(sandbox, &start).await?;
    let connection = describe_gate_connection(sandbox.container.engine, &name);
    run_engine_command(sandbox, &connection).await?;

    let opened_gate = ContainerGate {
        _process: process,
        _network: run_network,
    };
    Ok((ContainerNetwork::Gated { name, gate }, opened_gate))
}
