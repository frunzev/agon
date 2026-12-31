use std::io;
use std::path::Path;

use thiserror::Error;

use crate::agents::shared::{
    AgentChoice, AgentSandbox, ContainerSettings, LoginOwner, SandboxKind,
    build_subscription_environment, describe_subscription, is_agent_removed,
    list_kept_logins, locate_subscription_folder,
};

#[derive(Debug, Error)]
pub enum SubscriptionProblem {
    #[error("{0} is not logged in on this runner")]
    NotLoggedIn(String),
    #[error("the logins in the sandbox could not be read: {0}")]
    UnreadLogins(#[from] io::Error),
}

pub async fn enter_subscription(
    sandbox: AgentSandbox,
    choice: &AgentChoice,
    runner_data: &Path,
) -> Result<AgentSandbox, SubscriptionProblem> {
    if sandbox.kind == SandboxKind::LocalProcess {
        return enter_on_this_computer(sandbox, choice, runner_data);
    }

    let owner = LoginOwner {
        agent: choice.agent,
        subscription: choice.subscription,
    };
    let kept_logins = list_kept_logins(&sandbox, runner_data).await?;
    let login = kept_logins.into_iter().find(|login| login.owner == owner);
    if login.is_none() && choice.subscription.is_some() {
        let name = describe_subscription(choice.agent, choice.subscription);
        return Err(SubscriptionProblem::NotLoggedIn(name));
    }
    let container = ContainerSettings {
        login,
        ..sandbox.container
    };
    Ok(AgentSandbox {
        container,
        ..sandbox
    })
}

fn enter_on_this_computer(
    sandbox: AgentSandbox,
    choice: &AgentChoice,
    runner_data: &Path,
) -> Result<AgentSandbox, SubscriptionProblem> {
    let name = describe_subscription(choice.agent, choice.subscription);
    let Some(subscription) = choice.extra_subscription() else {
        if is_agent_removed(runner_data, choice.agent) {
            return Err(SubscriptionProblem::NotLoggedIn(name));
        }
        return Ok(sandbox);
    };
    let folder = locate_subscription_folder(runner_data, subscription);
    if !folder.is_dir() {
        return Err(SubscriptionProblem::NotLoggedIn(name));
    }

    let mut environment = sandbox.environment.clone();
    environment.extend(build_subscription_environment(choice.agent, &folder));
    Ok(AgentSandbox {
        environment,
        ..sandbox
    })
}
