use orchestration_hub::agent_event::{AgentEvent, ToolUse};
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::claude_lines::assistant_line;

pub fn claude_tool_line(tool_name: &str, input: &Value) -> String {
    let tool_use =
        json!({"type": "tool_use", "name": tool_name, "input": input});
    assistant_line(&json!([tool_use]))
}

pub fn read_first_description(
    agent_events: &[AgentEvent],
) -> Result<&str, TestCaseError> {
    let Some(AgentEvent::UsedTool(ToolUse { description, .. })) =
        agent_events.first()
    else {
        return Err(TestCaseError::fail(format!("{agent_events:?}")));
    };
    Ok(description)
}
