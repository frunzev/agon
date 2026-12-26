use orchestration_core::agent_place::AgentPlace;
use serde::Deserialize;
use serde_json::Value;

use crate::node::Node;
use crate::node_error::NodeError;
#[cfg(feature = "runner")]
use crate::runner_bridge::build_runner_image;

pub(super) const AGENT_PLACE_COMMAND_NAMES: [&str; 2] =
    ["choose_agent_offers", "build_runner_image"];

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum AgentPlaceCommand {
    ChooseAgentOffers { offers: Vec<AgentPlace> },
    BuildRunnerImage {},
}

pub(super) async fn handle_agent_place_command(
    node: &Node,
    command: &AgentPlaceCommand,
) -> Result<Value, NodeError> {
    match command {
        AgentPlaceCommand::ChooseAgentOffers { offers } => {
            node.choose_agent_offers(offers)?;
            Ok(Value::Null)
        }
        AgentPlaceCommand::BuildRunnerImage {} => {
            build_runner_image(node).await?;
            Ok(Value::Null)
        }
    }
}

#[cfg(not(feature = "runner"))]
fn build_runner_image(
    _node: &Node,
) -> std::future::Ready<Result<(), NodeError>> {
    std::future::ready(Err(NodeError::RunnerUnavailable))
}
