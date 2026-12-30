use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::agents::shared::{AgentOffer, OFFERED_AGENTS};
use crate::devices::{NodeError, encode_reply};

pub const AGENT_CATALOG_COMMAND_NAMES: [&str; 1] = ["agent_catalog"];

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub enum AgentCatalogCommand {
    AgentCatalog {},
}

#[derive(Debug, Serialize)]
struct AgentCatalogView {
    agents: [AgentOffer; OFFERED_AGENTS.len()],
}

pub fn handle_agent_catalog_command(
    command: &AgentCatalogCommand,
) -> Result<Value, NodeError> {
    match command {
        AgentCatalogCommand::AgentCatalog {} => {
            encode_reply(&AgentCatalogView {
                agents: OFFERED_AGENTS,
            })
        }
    }
}
