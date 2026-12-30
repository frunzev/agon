use super::tool_description::{KnownTool, describe_tool_use};
use super::tool_inputs::{GivenToolCall, ShapedTool, read_tool_call};

use crate::agents::features::run_agent::{AgentEvent, ToolUse};

pub(crate) fn use_tool(
    known_tools: &[KnownTool],
    shaped_tools: &[ShapedTool],
    given_call: &GivenToolCall,
    task_folder: &str,
) -> AgentEvent {
    let description = describe_tool_use(
        known_tools,
        given_call.tool_name,
        given_call.input,
        task_folder,
    );
    let call = read_tool_call(shaped_tools, given_call, task_folder);
    AgentEvent::UsedTool(ToolUse { description, call })
}
