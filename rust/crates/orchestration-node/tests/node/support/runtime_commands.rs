use orchestration_node::node_runtime::NodeRuntime;
use serde_json::Value;

use super::error_description::describe;
use super::reply_success::read_success;

pub fn run_on_runtime(
    runtime: &NodeRuntime,
    command: &Value,
) -> Result<Value, String> {
    let reply_text = runtime.handle_command(&command.to_string());
    let reply: Value = serde_json::from_str(&reply_text).map_err(describe)?;
    read_success(&reply)
}
