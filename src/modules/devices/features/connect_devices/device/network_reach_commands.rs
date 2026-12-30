use serde::Deserialize;
use serde_json::Value;

use crate::devices::shared::{NetworkReach, Node, NodeError, encode_reply};

pub const NETWORK_REACH_COMMAND_NAMES: [&str; 2] =
    ["network_reach", "choose_network_reach"];

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub enum NetworkReachCommand {
    NetworkReach {},
    ChooseNetworkReach { reach: NetworkReach },
}

pub fn handle_network_reach_command(
    node: &Node,
    command: &NetworkReachCommand,
) -> Result<Value, NodeError> {
    let peer_side = node.peer_side()?;
    match command {
        NetworkReachCommand::NetworkReach {} => {
            encode_reply(&peer_side.front_door().reach())
        }
        NetworkReachCommand::ChooseNetworkReach { reach } => {
            let reach_path = node.device_files().network_reach_path();
            peer_side.choose_reach(&reach_path, *reach)?;
            Ok(Value::Null)
        }
    }
}
