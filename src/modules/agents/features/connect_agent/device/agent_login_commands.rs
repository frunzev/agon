use serde::Deserialize;
use serde_json::Value;
use tokio::task::spawn_blocking;

use super::agent_login::choose_form;
use super::agent_login_status::read_agent_login_status;
use super::login_checks::{
    check_known_logins, describe_login_sandbox, list_login_places,
};
use crate::agents::features::connect_agent::{
    AgentEnvironment, LoginContainer, LoginState, LoginTarget, RemovedLogin,
};

use crate::devices::{Node, NodeError, encode_reply};

use super::agent_credentials::{AgentCredential, AgentCredentialKind};
use crate::agents::shared::{
    AgentKind, AgentPlace, ExtraSubscription, ExtraSubscriptionNumber,
    LoginOwner, forget_logins, keep_secret,
};

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub enum AgentLoginCommand {
    AgentLoginStatus {},
    StartAgentLogin {
        agent: AgentKind,
        #[serde(default)]
        subscription: Option<ExtraSubscriptionNumber>,
        place: AgentPlace,
    },
    ReadAgentLogin {},
    TypeAgentLogin {
        keys: String,
    },
    StopAgentLogin {},
    RemoveAgentSubscription {
        agent: AgentKind,
        #[serde(default)]
        subscription: Option<ExtraSubscriptionNumber>,
        place: AgentPlace,
    },
    SaveAgentApiKey {
        api_key: String,
    },
}

pub async fn handle_agent_login_command(
    node: &Node,
    command: AgentLoginCommand,
) -> Result<Value, NodeError> {
    if node.runner_state().settings_in_effect().is_none() {
        return Err(NodeError::RunnerUnavailable);
    }
    let desk = node.agent_login_desk();
    match command {
        AgentLoginCommand::AgentLoginStatus {} => {
            encode_reply(&read_agent_login_status(node).await?)
        }
        AgentLoginCommand::StartAgentLogin {
            agent,
            subscription,
            place,
        } => {
            let owner = LoginOwner {
                agent,
                subscription,
            };
            open_login(node, owner, place).await?;
            Ok(Value::Null)
        }
        AgentLoginCommand::ReadAgentLogin {} => encode_reply(&desk.read()),
        AgentLoginCommand::TypeAgentLogin { keys } => {
            desk.type_keys(&keys)?;
            Ok(Value::Null)
        }
        AgentLoginCommand::StopAgentLogin {} => {
            desk.close().await?;
            Ok(Value::Null)
        }
        AgentLoginCommand::RemoveAgentSubscription {
            agent,
            subscription,
            place,
        } => {
            let owner = LoginOwner {
                agent,
                subscription,
            };
            encode_reply(&remove_subscription(node, owner, place).await?)
        }
        AgentLoginCommand::SaveAgentApiKey { api_key } => {
            keep_api_key(node, &api_key).await?;
            Ok(Value::Null)
        }
    }
}

async fn open_login(
    node: &Node,
    owner: LoginOwner,
    place: AgentPlace,
) -> Result<(), NodeError> {
    let desk = node.agent_login_desk();
    if desk.is_busy() {
        return Err(NodeError::AgentLoginOpen);
    }
    let target = prepare_login_target(node, owner, place)?;
    let container = match place {
        AgentPlace::LocalProcess => None,
        AgentPlace::Container => {
            let sandbox = describe_login_sandbox(node)?;
            let runner_data = node.data_directory();
            let removals = desk.removals();
            Some(LoginContainer::open(sandbox, runner_data, removals).await?)
        }
    };
    desk.open(&target, container)
}

async fn keep_api_key(node: &Node, api_key: &str) -> Result<(), NodeError> {
    let kind = AgentCredentialKind::ApiKey;
    let credential = AgentCredential::new(kind, api_key)?;
    let owner = LoginOwner {
        agent: AgentKind::ClaudeCode,
        subscription: None,
    };
    let sandbox = describe_login_sandbox(node)?;
    let runner_data = node.data_directory();
    let secret = credential.secret();
    let form = choose_form(kind);
    keep_secret(&sandbox, runner_data, owner, form, secret)
        .await
        .map_err(|problem| NodeError::SandboxUnreachable(problem.to_string()))
}

fn prepare_login_target(
    node: &Node,
    owner: LoginOwner,
    place: AgentPlace,
) -> Result<LoginTarget, NodeError> {
    let is_on_this_computer = place == AgentPlace::LocalProcess;
    if is_on_this_computer && !list_login_places(node)?.contains(&place) {
        return Err(NodeError::SandboxStaysOn);
    }
    let folders = node.known_logins().subscription_folders().clone();
    let agent = owner.agent;
    let environment = owner
        .subscription
        .filter(|_number| is_on_this_computer)
        .map_or_else(AgentEnvironment::new, |number| {
            folders.build_environment(ExtraSubscription { agent, number })
        });
    Ok(LoginTarget {
        agent,
        subscription: owner.subscription,
        place,
        environment,
        folders,
    })
}

async fn remove_subscription(
    node: &Node,
    owner: LoginOwner,
    place: AgentPlace,
) -> Result<RemovedLogin, NodeError> {
    let is_login_open = node
        .agent_login_desk()
        .read()
        .is_some_and(|login| login.state == LoginState::Running);
    if is_login_open {
        return Err(NodeError::AgentLoginOpen);
    }

    let removal = match place {
        AgentPlace::LocalProcess => remove_from_computer(node, owner).await,
        AgentPlace::Container => remove_from_sandbox(node, owner).await,
    };
    check_known_logins(node).await?;
    removal
}

async fn remove_from_sandbox(
    node: &Node,
    owner: LoginOwner,
) -> Result<RemovedLogin, NodeError> {
    let sandbox = describe_login_sandbox(node)?;
    forget_logins(&sandbox, node.data_directory(), owner)
        .await
        .map_err(|problem| {
            NodeError::SandboxUnreachable(problem.to_string())
        })?;
    Ok(RemovedLogin::MayStayValid)
}

async fn remove_from_computer(
    node: &Node,
    owner: LoginOwner,
) -> Result<RemovedLogin, NodeError> {
    let folders = node.known_logins().subscription_folders().clone();
    let agent = owner.agent;
    let Some(number) = owner.subscription else {
        folders.stop_using(agent)?;
        return Ok(RemovedLogin::Ended);
    };
    let logs_out =
        list_login_places(node)?.contains(&AgentPlace::LocalProcess);
    let removed = ExtraSubscription { agent, number };
    spawn_blocking(move || folders.remove(removed, logs_out)).await?
}
