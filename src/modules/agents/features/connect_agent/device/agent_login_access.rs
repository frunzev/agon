#[cfg(feature = "runner")]
use super::agent_reporting::list_runner_agents;
#[cfg(feature = "runner")]
use crate::agents::features::connect_agent::{AgentLoginDesk, KnownLogins};
#[cfg(feature = "runner")]
use crate::agents::shared::{AgentLoginState, AgentPlace, RunnerAgent};

use crate::devices::Node;

use super::agent_credentials::AgentCredentials;

impl Node {
    #[must_use]
    pub fn agent_credentials(&self) -> &AgentCredentials {
        &self.agent_credentials
    }

    #[cfg(feature = "runner")]
    pub(crate) fn agent_login_desk(&self) -> &AgentLoginDesk {
        &self.agent_login_desk
    }

    #[cfg(feature = "runner")]
    pub fn known_logins(&self) -> &KnownLogins {
        &self.known_logins
    }

    #[cfg(feature = "runner")]
    pub(crate) fn list_agents(
        &self,
        offers: &[AgentPlace],
    ) -> Vec<RunnerAgent> {
        let settings = self.runner_state.settings_in_effect();
        let container_variables = settings
            .map(|settings| settings.passed_environment)
            .unwrap_or_default();
        let checked = self.known_logins.read_latest();
        let mut agents =
            list_runner_agents(offers, &checked, &container_variables);
        let folders = self.known_logins.subscription_folders();
        for listed in &mut agents {
            let is_first_here = listed.place == AgentPlace::LocalProcess
                && listed.subscription.is_none();
            if is_first_here && folders.is_removed(listed.agent) {
                listed.state = AgentLoginState::NotLoggedIn;
            }
        }
        agents
    }
}
