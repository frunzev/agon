use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use orchestration_core::identifiers::DeviceId;
use orchestration_runner::runner_configuration::RunnerConfiguration;

use super::agent_placing::{find_settings_place, offer_sandboxes};
use super::configuration_building::{
    build_runner_configuration, describe_sandbox, pick_passed_environment,
};
use super::credential_passing::pass_agent_credential;
use super::host_detection::{detect_container_sandbox, read_host_facts};
use crate::agent_credentials::AgentCredential;
use crate::node_error::NodeError;
use crate::runner_settings::{RunnerSettings, SandboxSettings};
use crate::runner_state::RunnerState;

#[derive(Debug)]
pub(super) struct PreparedRunner {
    pub(super) starting_settings: RunnerSettings,
    detected_container: SandboxSettings,
    starting_configuration: RunnerConfiguration,
    agent_environment: BTreeMap<String, String>,
}

impl PreparedRunner {
    pub(super) fn prepare(
        starting_settings: RunnerSettings,
        data_directory: &Path,
        claim_interval: Duration,
    ) -> Result<Self, NodeError> {
        let process_environment: BTreeMap<String, String> =
            std::env::vars().collect();
        let agent_environment =
            pick_passed_environment(&starting_settings, &process_environment)?;
        let starting_configuration = build_runner_configuration(
            &starting_settings,
            std::slice::from_ref(&starting_settings.sandbox),
            data_directory,
            claim_interval,
            &process_environment,
        )?;
        Ok(Self {
            starting_settings,
            detected_container: detect_container_sandbox(&read_host_facts()),
            starting_configuration,
            agent_environment,
        })
    }

    pub(super) fn choose_offered_sandboxes(
        &self,
        runner_state: &RunnerState,
    ) -> Vec<SandboxSettings> {
        let starting_place =
            find_settings_place(&self.starting_settings.sandbox);
        let offers = runner_state
            .chosen_offers()
            .unwrap_or_else(|| vec![starting_place]);
        offer_sandboxes(
            &self.starting_settings,
            &offers,
            &self.detected_container,
        )
    }

    pub(super) fn configure_for_device(
        &self,
        working_sandboxes: &[SandboxSettings],
        container_credential: Option<&AgentCredential>,
        device_id: DeviceId,
    ) -> RunnerConfiguration {
        let configuration = self.starting_configuration.clone();
        let clone_source = configuration.clone_source.on_device(device_id);
        let mut sandboxes = Vec::new();
        for working_sandbox in working_sandboxes {
            let sandbox = describe_sandbox(
                working_sandbox,
                self.agent_environment.clone(),
            );
            sandboxes
                .push(pass_agent_credential(&sandbox, container_credential));
        }
        RunnerConfiguration {
            clone_source,
            sandboxes,
            ..configuration
        }
    }
}
