use orchestration_core::agent_kind_label::describe_agent_kind;
use orchestration_core::agent_place::AgentPlace;
use orchestration_core::agent_subscription::{
    ExtraSubscription, ExtraSubscriptionNumber,
};
use orchestration_core::workflow::AgentKind;
use serde::Deserialize;
use serde_json::Value;
use tokio::task::spawn_blocking;

use super::agent_login_status::read_agent_login_status;
use crate::agent_credentials::{AgentCredential, AgentCredentialKind};
use crate::agent_login::{
    AgentEnvironment, LoginState, LoginTarget, RemovedLogin,
};
use crate::command_reply::encode_reply;
use crate::node::Node;
use crate::node_error::NodeError;

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum AgentLoginCommand {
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
    },
    SaveAgentApiKey {
        api_key: String,
    },
    ForgetAgentCredential {},
}

pub(super) async fn handle_agent_login_command(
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
            let target =
                prepare_login_target(node, agent, subscription, place)?;
            desk.open(&target, node.shared_agent_credentials())?;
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
        } => encode_reply(
            &remove_subscription(node, agent, subscription).await?,
        ),
        AgentLoginCommand::SaveAgentApiKey { api_key } => {
            let kind = AgentCredentialKind::ApiKey;
            let credential = AgentCredential::new(kind, &api_key)?;
            node.agent_credentials().keep(credential)?;
            let folders = node.known_logins().subscription_folders();
            folders.use_again(AgentKind::ClaudeCode)?;
            Ok(Value::Null)
        }
        AgentLoginCommand::ForgetAgentCredential {} => {
            node.agent_credentials().forget()?;
            Ok(Value::Null)
        }
    }
}

fn prepare_login_target(
    node: &Node,
    agent: AgentKind,
    subscription: Option<ExtraSubscriptionNumber>,
    place: AgentPlace,
) -> Result<LoginTarget, NodeError> {
    let environment = match subscription {
        Some(number) => {
            let subscription = ExtraSubscription { agent, number };
            prepare_subscription(node, subscription, place)?
        }
        None => AgentEnvironment::new(),
    };
    Ok(LoginTarget {
        agent,
        subscription,
        place,
        environment,
        folders: node.known_logins().subscription_folders().clone(),
    })
}

fn prepare_subscription(
    node: &Node,
    subscription: ExtraSubscription,
    place: AgentPlace,
) -> Result<AgentEnvironment, NodeError> {
    if place == AgentPlace::Container {
        let agent_name = describe_agent_kind(subscription.agent);
        return Err(NodeError::NoContainerLogin(agent_name));
    }
    let folders = node.known_logins().subscription_folders();
    Ok(folders.build_environment(subscription))
}

async fn remove_subscription(
    node: &Node,
    agent: AgentKind,
    subscription: Option<ExtraSubscriptionNumber>,
) -> Result<RemovedLogin, NodeError> {
    let is_login_open = node
        .agent_login_desk()
        .read()
        .is_some_and(|login| login.state == LoginState::Running);
    if is_login_open {
        return Err(NodeError::AgentLoginOpen);
    }

    let folders = node.known_logins().subscription_folders().clone();
    let removal = match subscription {
        Some(number) => {
            let removed = ExtraSubscription { agent, number };
            spawn_blocking(move || folders.remove(removed)).await?
        }
        None => stop_using_agent(node, agent),
    };
    node.known_logins().check_again().await?;
    removal
}

fn stop_using_agent(
    node: &Node,
    agent: AgentKind,
) -> Result<RemovedLogin, NodeError> {
    node.known_logins()
        .subscription_folders()
        .stop_using(agent)?;
    if agent == AgentKind::ClaudeCode {
        node.agent_credentials().forget()?;
    }
    Ok(RemovedLogin::Ended)
}
