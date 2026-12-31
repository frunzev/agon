use std::path::Path;

use agon_shared::processes::CommandSpecification;

use super::container_options::LOCKED_DOWN;
use super::container_shells::describe_engine_command;
use super::sandbox::{ContainerEngine, ContainerSettings};

const RUN_LABEL: &str = "agents-orchestration.run";
const RUNNER_LABEL: &str = "agents-orchestration.runner";
const GATE_SCRIPT: &str = include_str!("container_gate.js");
const GATE_OPTIONS: [&str; 6] = [
    "--rm",
    "--read-only",
    "--sysctl",
    "net.ipv4.ip_forward=0",
    "--entrypoint",
    "node",
];
const WITHOUT_HOST_ADDRESS: &[&str] = &[
    "--opt",
    "com.docker.network.bridge.gateway_mode_ipv4=isolated",
    "--opt",
    "com.docker.network.bridge.gateway_mode_ipv6=isolated",
];
const WITHOUT_NAME_SERVER: &[&str] = &["--disable-dns"];
const PLAINLY_INTERNAL: &[&str] = &[];

#[must_use]
pub(crate) fn describe_run_label(network: &str) -> String {
    format!("{RUN_LABEL}={network}")
}

pub(super) fn describe_runner_label(runner_data: &Path) -> String {
    format!("{RUNNER_LABEL}={}", runner_data.display())
}

#[must_use]
pub fn describe_network_creations(
    engine: ContainerEngine,
    network: &str,
    runner_data: &Path,
) -> Vec<CommandSpecification> {
    let strictest_first: &[&[&str]] = match engine {
        ContainerEngine::Docker => &[WITHOUT_HOST_ADDRESS, PLAINLY_INTERNAL],
        ContainerEngine::Podman => &[WITHOUT_NAME_SERVER],
    };
    let label = describe_runner_label(runner_data);
    let mut creations = Vec::new();
    for closing_options in strictest_first {
        let mut arguments =
            vec!["network", "create", "--internal", "--label", &label];
        arguments.extend(*closing_options);
        arguments.push(network);
        creations.push(describe_engine_command(engine, &arguments));
    }
    creations
}

#[must_use]
pub fn describe_gate_start(
    container: &ContainerSettings,
    network: &str,
    allowed_hosts: &[String],
) -> CommandSpecification {
    let label = describe_run_label(network);
    let mut arguments = vec![
        "run",
        "--name",
        network,
        "--network",
        network,
        "--label",
        &label,
    ];
    arguments.extend(LOCKED_DOWN);
    arguments.extend(GATE_OPTIONS);
    arguments.extend([container.image.as_str(), "-e", GATE_SCRIPT, "--"]);
    for allowed_host in allowed_hosts {
        arguments.push(allowed_host);
    }
    describe_engine_command(container.engine, &arguments)
}

#[must_use]
pub fn describe_gate_connection(
    engine: ContainerEngine,
    network: &str,
) -> CommandSpecification {
    let outside_network = match engine {
        ContainerEngine::Docker => "bridge",
        ContainerEngine::Podman => "podman",
    };
    let arguments = ["network", "connect", outside_network, network];
    describe_engine_command(engine, &arguments)
}

#[must_use]
pub fn describe_run_search(
    engine: ContainerEngine,
    network: &str,
) -> CommandSpecification {
    let filter = format!("label={}", describe_run_label(network));
    let arguments = ["ps", "--all", "--quiet", "--filter", &filter];
    describe_engine_command(engine, &arguments)
}

#[must_use]
pub fn describe_container_removal(
    engine: ContainerEngine,
    containers: &[&str],
) -> CommandSpecification {
    let mut arguments = vec!["rm", "--force"];
    arguments.extend(containers);
    describe_engine_command(engine, &arguments)
}

#[must_use]
pub fn describe_network_removal(
    engine: ContainerEngine,
    network: &str,
) -> CommandSpecification {
    describe_engine_command(engine, &["network", "rm", network])
}

#[must_use]
pub fn describe_network_search(
    engine: ContainerEngine,
    runner_data: &Path,
) -> CommandSpecification {
    let filter = format!("label={}", describe_runner_label(runner_data));
    let arguments = [
        "network",
        "ls",
        "--filter",
        &filter,
        "--format",
        "{{.Name}}",
    ];
    describe_engine_command(engine, &arguments)
}
