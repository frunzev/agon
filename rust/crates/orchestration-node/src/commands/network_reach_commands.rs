use orchestration_p2p::surroundings::NetworkReach;
use serde::Deserialize;
use serde_json::Value;

use crate::command_reply::encode_reply;
use crate::node::Node;
use crate::node_error::NodeError;

pub(super) const NETWORK_REACH_COMMAND_NAMES: [&str; 2] =
    ["network_reach", "choose_network_reach"];

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum NetworkReachCommand {
    NetworkReach {},
    ChooseNetworkReach { reach: NetworkReach },
}

pub(super) fn handle_network_reach_command(
    node: &Node,
    command: &NetworkReachCommand,
) -> Result<Value, NodeError> {
    let peer_side = node.peer_side()?;
    let reach_choice = peer_side.reach_choice();
    match command {
        NetworkReachCommand::NetworkReach {} => {
            encode_reply(&reach_choice.chosen_reach())
        }
        NetworkReachCommand::ChooseNetworkReach { reach } => {
            reach_choice.choose(*reach)?;
            Ok(Value::Null)
        }
    }
}
