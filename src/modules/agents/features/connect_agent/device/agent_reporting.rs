use crate::agents::features::connect_agent::{
    CheckedLogins, LocalLogins, list_key_variables,
};
use crate::agents::shared::{
    AGENT_CATALOG, AgentKind, AgentLoginState, AgentPlace, LoginVolume,
    RunnerAgent,
};

#[must_use]
pub fn list_runner_agents(
    offers: &[AgentPlace],
    checked: &CheckedLogins,
    container_variables: &[String],
) -> Vec<RunnerAgent> {
    let mut runner_agents = Vec::new();
    for place in offers {
        match place {
            AgentPlace::LocalProcess => {
                runner_agents.extend(list_local_agents(checked.logins));
                runner_agents.extend(checked.extra_logins.iter().copied());
            }
            AgentPlace::Container => {
                runner_agents.extend(list_container_agents(
                    checked.kept_logins.as_deref(),
                    container_variables,
                ));
            }
        }
    }
    runner_agents
}

fn list_local_agents(local_logins: LocalLogins) -> Vec<RunnerAgent> {
    let mut local_agents = Vec::new();
    for offer in AGENT_CATALOG {
        local_agents.push(RunnerAgent {
            agent: offer.agent,
            subscription: None,
            place: AgentPlace::LocalProcess,
            state: local_logins.state_of(offer.agent),
        });
    }
    local_agents
}

pub(super) fn list_container_agents(
    kept_logins: Option<&[LoginVolume]>,
    container_variables: &[String],
) -> Vec<RunnerAgent> {
    let mut container_agents = Vec::new();
    for offer in AGENT_CATALOG {
        container_agents.push(RunnerAgent {
            agent: offer.agent,
            subscription: None,
            place: AgentPlace::Container,
            state: find_container_login(
                offer.agent,
                kept_logins,
                container_variables,
            ),
        });
    }
    for kept in kept_logins.unwrap_or_default() {
        if kept.owner.subscription.is_some() {
            container_agents.push(RunnerAgent {
                agent: kept.owner.agent,
                subscription: kept.owner.subscription,
                place: AgentPlace::Container,
                state: AgentLoginState::LoggedIn,
            });
        }
    }
    container_agents
}

fn find_container_login(
    agent: AgentKind,
    kept_logins: Option<&[LoginVolume]>,
    container_variables: &[String],
) -> AgentLoginState {
    let has_key = list_key_variables(agent)
        .iter()
        .any(|key| container_variables.iter().any(|name| name == key));
    let Some(kept_logins) = kept_logins.filter(|_kept| !has_key) else {
        return if has_key {
            AgentLoginState::LoggedIn
        } else {
            AgentLoginState::Unknown
        };
    };
    let has_login = kept_logins.iter().any(|kept| {
        kept.owner.agent == agent && kept.owner.subscription.is_none()
    });
    if has_login {
        return AgentLoginState::LoggedIn;
    }
    AgentLoginState::NotLoggedIn
}
