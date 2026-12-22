use orchestration_hub::agent_event::{AgentEvent, ToolUse};
use proptest::prelude::*;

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
