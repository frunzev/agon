use orchestration_node::node_runtime::NodeRuntime;
use serde_json::Value;

pub fn send_command(runtime: &NodeRuntime, command: &Value) -> Value {
    let reply_text = runtime.handle_command(&command.to_string());
    serde_json::from_str(&reply_text).unwrap_or(Value::Null)
}
