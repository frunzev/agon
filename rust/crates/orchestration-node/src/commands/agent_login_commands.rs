use orchestration_core::agent_place::AgentPlace;
use orchestration_core::workflow::AgentKind;
use serde::Deserialize;
use serde_json::Value;

use super::agent_login_status::read_agent_login_status;
use crate::agent_credentials::{AgentCredential, AgentCredentialKind};
use crate::command_reply::encode_reply;
use crate::node::Node;
use crate::node_error::NodeError;

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum AgentLoginCommand {
    AgentLoginStatus {},
    StartAgentLogin { agent: AgentKind, place: AgentPlace },
    ReadAgentLogin {},
    TypeAgentLogin { keys: String },
    StopAgentLogin {},
    SaveAgentApiKey { api_key: String },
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
            encode_reply(&read_agent_login_status(node).await)
        }
        AgentLoginCommand::StartAgentLogin { agent, place } => {
            desk.open(agent, place, node.shared_agent_credentials())?;
            Ok(Value::Null)
        }
        AgentLoginCommand::ReadAgentLogin {} => encode_reply(&desk.read()),
        AgentLoginCommand::TypeAgentLogin { keys } => {
            desk.type_keys(&keys)?;
            Ok(Value::Null)
        }
        AgentLoginCommand::StopAgentLogin {} => {
            desk.close()?;
            Ok(Value::Null)
        }
        AgentLoginCommand::SaveAgentApiKey { api_key } => {
            let kind = AgentCredentialKind::ApiKey;
            let credential = AgentCredential::new(kind, &api_key)?;
            node.agent_credentials().keep(credential)?;
            Ok(Value::Null)
        }
        AgentLoginCommand::ForgetAgentCredential {} => {
            node.agent_credentials().forget()?;
            Ok(Value::Null)
        }
    }
}
