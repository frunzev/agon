use std::path::Path;

use crate::agents::shared::{
    AgentPlace, SandboxEngine, SandboxSettings, choose_local_image,
};
use crate::devices::NodeError;
use crate::tasks::{RunnerSettings, RunnerState};

#[must_use]
pub fn offer_sandboxes(
    settings: &RunnerSettings,
    offers: &[AgentPlace],
    detected_container: &SandboxSettings,
) -> Vec<SandboxSettings> {
    let mut sandboxes = Vec::new();
    for offer in offers {
        let sandbox = match (offer, &settings.sandbox) {
            (AgentPlace::LocalProcess, _) => SandboxSettings::LocalProcess,
            (AgentPlace::Container, SandboxSettings::Container { .. }) => {
                settings.sandbox.clone()
            }
            (AgentPlace::Container, SandboxSettings::LocalProcess) => {
                detected_container.clone()
            }
        };
        sandboxes.push(sandbox);
    }
    sandboxes
}

pub fn list_offered_places(
    runner_state: &RunnerState,
    settings: &RunnerSettings,
) -> Vec<AgentPlace> {
    let starting_place = find_settings_place(&settings.sandbox);
    runner_state
        .chosen_offers()
        .unwrap_or_else(|| vec![starting_place])
}

pub fn find_offered_engine(
    runner_state: &RunnerState,
    runner_data: &Path,
) -> Result<Option<SandboxEngine>, NodeError> {
    let settings = runner_state
        .settings_in_effect()
        .ok_or(NodeError::RunnerUnavailable)?;
    let offered_places = list_offered_places(runner_state, &settings);
    if !offered_places.contains(&AgentPlace::Container) {
        return Ok(None);
    }
    let image = choose_local_image(settings.sandbox);
    Ok(Some(SandboxEngine::of_runner(runner_data, image)))
}

#[must_use]
pub fn find_settings_place(sandbox: &SandboxSettings) -> AgentPlace {
    match sandbox {
        SandboxSettings::LocalProcess => AgentPlace::LocalProcess,
        SandboxSettings::Container { .. } => AgentPlace::Container,
    }
}
