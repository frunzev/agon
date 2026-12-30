use std::path::Path;

use agon_modules::agents::{
    AgentEvent, AgentKind, AgentOutputReader, CONTAINER_WORKSPACE_DIRECTORY,
};

pub fn parse_agent_line(agent: AgentKind, line: &str) -> Vec<AgentEvent> {
    let task_folder = Path::new(CONTAINER_WORKSPACE_DIRECTORY);
    let reader = AgentOutputReader::new(agent, task_folder);
    let (_reader_after_the_line, agent_events) = reader.read_line(line);
    agent_events
}
