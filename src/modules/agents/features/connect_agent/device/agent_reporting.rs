use crate::agents::features::connect_agent::{
    LocalLogins, list_key_variables,
};
use crate::agents::shared::{
    AGENT_CATALOG, AgentKind, AgentLoginState, AgentPlace, RunnerAgent,
};

#[must_use]
pub fn list_runner_agents(
    offers: &[AgentPlace],
    local_logins: LocalLogins,
    container_variables: &[String],
) -> Vec<RunnerAgent> {
    let mut runner_agents = Vec::new();
    for place in offers {
        for offer in AGENT_CATALOG {
            let agent = offer.agent;
            let state = match place {
                AgentPlace::LocalProcess => local_logins.state_of(agent),
                AgentPlace::Container => {
                    describe_container_login(agent, container_variables)
                }
            };
            runner_agents.push(RunnerAgent {
                agent,
                subscription: None,
                place: *place,
                state,
            });
        }
    }
    runner_agents
}

fn describe_container_login(
    agent: AgentKind,
    container_variables: &[String],
) -> AgentLoginState {
    let has_key = list_key_variables(agent)
        .iter()
        .any(|key| container_variables.iter().any(|name| name == key));
    if has_key {
        return AgentLoginState::LoggedIn;
    }
    AgentLoginState::NotLoggedIn
}
