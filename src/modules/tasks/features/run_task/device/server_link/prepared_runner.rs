use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use agon_shared::ids::DeviceId;

use crate::agents::{
    SandboxEngine, SandboxSettings, build_runner_configuration,
    describe_sandbox, detect_sandbox, list_offered_places, offer_sandboxes,
    pick_passed_environment,
};
use crate::devices::NodeError;
use crate::tasks::features::run_task::RunnerConfiguration;

use crate::tasks::features::run_task::{RunnerSettings, RunnerState};

#[derive(Debug)]
pub struct PreparedRunner {
    pub(crate) starting_settings: RunnerSettings,
    detected_container: SandboxSettings,
    starting_configuration: RunnerConfiguration,
    agent_environment: BTreeMap<String, String>,
}

impl PreparedRunner {
    pub(crate) fn prepare(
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
            detected_container: detect_sandbox(),
            starting_configuration,
            agent_environment,
        })
    }

    pub(crate) fn choose_offered_sandboxes(
        &self,
        runner_state: &RunnerState,
    ) -> Vec<SandboxSettings> {
        let settings = &self.starting_settings;
        let offers = list_offered_places(runner_state, settings);
        offer_sandboxes(settings, &offers, &self.detected_container)
    }

    pub(crate) fn describe_engine(&self, image: &str) -> SandboxEngine {
        let hidden_folders = &self.starting_configuration.hidden_folders;
        let runner_data = &hidden_folders.runner_data;
        SandboxEngine::of_runner(runner_data, image.to_owned())
    }

    pub(crate) fn configure_for_device(
        &self,
        working_sandboxes: &[SandboxSettings],
        device_id: DeviceId,
    ) -> RunnerConfiguration {
        let configuration = self.starting_configuration.clone();
        let clone_source = configuration.clone_source.on_device(device_id);
        let mut sandboxes = Vec::new();
        for working_sandbox in working_sandboxes {
            sandboxes.push(describe_sandbox(
                working_sandbox,
                &configuration.hidden_folders.runner_data,
                self.agent_environment.clone(),
            ));
        }
        RunnerConfiguration {
            sandboxes,
            clone_source,
            ..configuration
        }
    }
}
