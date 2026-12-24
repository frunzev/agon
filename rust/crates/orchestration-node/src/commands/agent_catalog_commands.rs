use orchestration_core::agent_catalog::{AGENT_CATALOG, AgentOffer};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::command_reply::encode_reply;
use crate::node_error::NodeError;

pub(super) const AGENT_CATALOG_COMMAND_NAMES: [&str; 1] = ["agent_catalog"];

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum AgentCatalogCommand {
    AgentCatalog {},
}

#[derive(Debug, Serialize)]
struct AgentCatalogView {
    agents: [AgentOffer; AGENT_CATALOG.len()],
}

pub(super) fn handle_agent_catalog_command(
    command: &AgentCatalogCommand,
) -> Result<Value, NodeError> {
    match command {
        AgentCatalogCommand::AgentCatalog {} => {
            encode_reply(&AgentCatalogView {
                agents: AGENT_CATALOG,
            })
        }
    }
}
