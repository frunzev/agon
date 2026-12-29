use std::path::Path;

use orchestration_core::workflow::AgentKind;
use orchestration_hub::agent_event::AgentEvent;
use orchestration_hub::agent_output::AgentOutputReader;
use orchestration_hub::workspace_mounts::CONTAINER_WORKSPACE_DIRECTORY;

pub fn read_events(agent: AgentKind, lines: &[String]) -> Vec<AgentEvent> {
    let task_folder = Path::new(CONTAINER_WORKSPACE_DIRECTORY);
    let mut reader = AgentOutputReader::new(agent, task_folder);
    let mut agent_events = Vec::new();
    for line in lines {
        let (next_reader, line_events) = reader.read_line(line);
        reader = next_reader;
        agent_events.extend(line_events);
    }
    agent_events.extend(reader.read_end_of_output());
    agent_events
}
