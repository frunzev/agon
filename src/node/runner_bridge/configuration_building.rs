use std::collections::BTreeMap;
use std::env;
use std::path::Path;
use std::time::Duration;

use crate::device_files::{
    REPOSITORY_CACHE_DIRECTORY_NAME, WORKTREES_DIRECTORY_NAME,
};
use crate::node_error::NodeError;
use crate::runner_settings::{
    ContainerEngineChoice, RunnerSettings, SandboxSettings,
};
use orchestration_core::device::{RunnerLink, SandboxKind};
use orchestration_hub::clone_source::CloneSource;
use orchestration_hub::container_network::ContainerNetwork;
use orchestration_hub::local_process_guard::GUARDS_LOCAL_PROCESSES;
use orchestration_hub::sandbox::{ContainerEngine, ContainerSettings};
use orchestration_runner::agent_sandbox::AgentSandbox;
use orchestration_runner::run_guard::HiddenFolders;
use orchestration_runner::runner_configuration::{
    RunnerConfiguration, RunnerIntervals, WorktreeRoots,
    validate_configuration,
};

use super::host_detection::DEFAULT_ALLOWED_HOSTS;

const RUNNER_LINK: RunnerLink = RunnerLink::LocalNetwork;

pub fn build_runner_configuration(
    settings: &RunnerSettings,
    offered_sandboxes: &[SandboxSettings],
    data_directory: &Path,
    claim_interval: Duration,
    process_environment: &BTreeMap<String, String>,
) -> Result<RunnerConfiguration, NodeError> {
    let agent_environment =
        pick_passed_environment(settings, process_environment)?;
    let mut sandboxes = Vec::new();
    for offered in offered_sandboxes {
        sandboxes.push(describe_sandbox(offered, agent_environment.clone()));
    }
    let worktree_roots = WorktreeRoots {
        cache_root: data_directory.join(REPOSITORY_CACHE_DIRECTORY_NAME),
        worktrees_root: data_directory.join(WORKTREES_DIRECTORY_NAME),
    };
    let configuration = RunnerConfiguration {
        labels: settings.labels.clone(),
        slot_capacity: settings.slot_capacity,
        link: RUNNER_LINK,
        sandboxes,
        hidden_folders: hide_from_agents(data_directory)?,
        worktree_roots,
        clone_source: describe_clone_source(settings)?,
        intervals: RunnerIntervals::claiming_every(claim_interval),
    };
    validate_configuration(&configuration).map_err(|problem| {
        NodeError::Startup(format!("invalid runner settings: {problem}"))
    })?;
    Ok(configuration)
}

pub(super) fn hide_from_agents(
    data_directory: &Path,
) -> Result<HiddenFolders, NodeError> {
    Ok(HiddenFolders {
        home: env::home_dir().ok_or(NodeError::NoHomeFolder)?,
        runner_data: data_directory.to_path_buf(),
    })
}

fn describe_clone_source(
    settings: &RunnerSettings,
) -> Result<CloneSource, NodeError> {
    let Some(template) = &settings.clone_url_template else {
        return Ok(CloneSource::standard());
    };
    CloneSource::from_template(template).map_err(|problem| {
        NodeError::Startup(format!("invalid runner settings: {problem}"))
    })
}

pub(super) fn pick_passed_environment(
    settings: &RunnerSettings,
    process_environment: &BTreeMap<String, String>,
) -> Result<BTreeMap<String, String>, NodeError> {
    let mut agent_environment = BTreeMap::new();
    for name in &settings.passed_environment {
        let Some(value) = process_environment.get(name) else {
            return Err(NodeError::Startup(format!(
                "invalid runner settings: passed_environment names \
                 {name}, which is not set for this runner"
            )));
        };
        agent_environment.insert(name.clone(), value.clone());
    }
    Ok(agent_environment)
}

pub(super) fn describe_sandbox(
    sandbox: &SandboxSettings,
    agent_environment: BTreeMap<String, String>,
) -> AgentSandbox {
    match sandbox {
        SandboxSettings::LocalProcess => AgentSandbox {
            kind: SandboxKind::LocalProcess,
            container: unused_container(),
            allowed_hosts: list_local_process_hosts(),
            environment: agent_environment,
            network: ContainerNetwork::Closed,
        },
        SandboxSettings::Container {
            engine,
            image,
            allowed_hosts,
        } => AgentSandbox {
            kind: SandboxKind::Container,
            container: ContainerSettings {
                engine: choose_engine(*engine),
                image: image.clone(),
            },
            allowed_hosts: allowed_hosts.clone(),
            environment: agent_environment,
            network: ContainerNetwork::Closed,
        },
    }
}

fn list_local_process_hosts() -> Vec<String> {
    let guarded_hosts = GUARDS_LOCAL_PROCESSES
        .then(|| DEFAULT_ALLOWED_HOSTS.map(str::to_owned).to_vec());
    guarded_hosts.unwrap_or_default()
}

fn unused_container() -> ContainerSettings {
    ContainerSettings {
        engine: ContainerEngine::Docker,
        image: String::new(),
    }
}

pub(crate) fn choose_engine(engine: ContainerEngineChoice) -> ContainerEngine {
    match engine {
        ContainerEngineChoice::Docker => ContainerEngine::Docker,
        ContainerEngineChoice::Podman => ContainerEngine::Podman,
    }
}
