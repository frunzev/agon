#[cfg(feature = "runner")]
use std::sync::Arc;

use super::Node;
use crate::agent_credentials::AgentCredentials;
#[cfg(feature = "runner")]
use crate::agent_login::{AgentLoginDesk, KnownLogins};
#[cfg(feature = "runner")]
use crate::runner_bridge::list_runner_agents;
#[cfg(feature = "runner")]
use orchestration_core::agent_place::AgentPlace;
#[cfg(feature = "runner")]
use orchestration_core::runner_agents::{AgentLoginState, RunnerAgent};

impl Node {
    #[must_use]
    pub fn agent_credentials(&self) -> &AgentCredentials {
        &self.agent_credentials
    }

    #[cfg(feature = "runner")]
    pub(crate) fn shared_agent_credentials(&self) -> Arc<AgentCredentials> {
        Arc::clone(&self.agent_credentials)
    }

    #[cfg(feature = "runner")]
    pub(crate) fn agent_login_desk(&self) -> &AgentLoginDesk {
        &self.agent_login_desk
    }

    #[cfg(feature = "runner")]
    pub(crate) fn known_logins(&self) -> &KnownLogins {
        &self.known_logins
    }

    #[cfg(feature = "runner")]
    pub(crate) fn list_agents(
        &self,
        offers: &[AgentPlace],
    ) -> Vec<RunnerAgent> {
        let settings = self.runner_state.settings_in_effect();
        let mut container_variables = settings
            .map(|settings| settings.passed_environment)
            .unwrap_or_default();
        if let Some(credential) = self.agent_credentials.current() {
            container_variables
                .push(credential.environment_variable().to_owned());
        }
        let local_logins = self.known_logins.read_latest();
        let mut agents =
            list_runner_agents(offers, local_logins, &container_variables);
        let folders = self.known_logins.subscription_folders();
        for listed in &mut agents {
            if folders.is_removed(listed.agent) {
                listed.state = AgentLoginState::NotLoggedIn;
            }
        }
        if offers.contains(&AgentPlace::LocalProcess) {
            agents.extend(self.known_logins.list_extra_logins());
        }
        agents
    }
}
