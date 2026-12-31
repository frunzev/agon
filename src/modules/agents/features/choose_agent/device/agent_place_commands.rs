use serde::Deserialize;
use serde_json::Value;

#[cfg(feature = "runner")]
use super::image_build::build_runner_image;
use crate::agents::shared::AgentPlace;
use crate::devices::{Node, NodeError};

pub const AGENT_PLACE_COMMAND_NAMES: [&str; 2] =
    ["choose_agent_offers", "build_runner_image"];

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub enum AgentPlaceCommand {
    ChooseAgentOffers {
        offers: Vec<AgentPlace>,
        #[serde(default)]
        accepts_danger: bool,
    },
    BuildRunnerImage {},
}

pub async fn handle_agent_place_command(
    node: &Node,
    command: &AgentPlaceCommand,
) -> Result<Value, NodeError> {
    match command {
        AgentPlaceCommand::ChooseAgentOffers {
            offers,
            accepts_danger,
        } => {
            node.choose_agent_offers(offers, *accepts_danger)?;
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
