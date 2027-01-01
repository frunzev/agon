use std::collections::BTreeMap;

use agon_modules::agents::{AgentPlace, FileDiff};
use agon_modules::projects::AgentAccess;
use agon_modules::tasks::RunEvent;
use serde_json::json;

use crate::support::runner::event_queries::log_lines;
use crate::support::runner::scripted_agent::ScriptedAgent;
use crate::support::runner::support::TestResult;

pub const REPOSITORY: &str = "app";

pub type DiffsOfCalls = BTreeMap<String, Vec<FileDiff>>;

pub fn start_editing_agent(
    files: &[(&str, &str)],
) -> TestResult<ScriptedAgent> {
    start_editing_agent_in(AgentPlace::Container, files)
}

pub fn start_editing_agent_in(
    place: AgentPlace,
    files: &[(&str, &str)],
) -> TestResult<ScriptedAgent> {
    let access = AgentAccess::ReadOnly;
    let mut agent = match place {
        AgentPlace::Container => {
            ScriptedAgent::in_repositories(&[REPOSITORY], files, access)?
        }
        AgentPlace::LocalProcess => {
            ScriptedAgent::on_this_computer(&[REPOSITORY], files, access)?
        }
    };
    agent.read_prompt();
    Ok(agent)
}

pub fn announce_writes(
    agent: &mut ScriptedAgent,
    call_id: &str,
    paths: &[String],
) {
    let mut tool_uses = Vec::new();
    for path in paths {
        tool_uses.push(json!({
            "type": "tool_use",
            "id": call_id,
            "name": "Write",
            "input": {"file_path": path, "content": ""},
        }));
    }
    agent.print_line(&json!({
        "type": "assistant",
        "message": {"content": tool_uses},
    }));
}

pub fn report_done(agent: &mut ScriptedAgent, call_id: &str) {
    agent.print_line(&json!({
        "type": "user",
        "message": {"role": "user", "content": [{
            "type": "tool_result",
            "tool_use_id": call_id,
            "content": "done",
        }]},
    }));
    agent.wait_for_the_runner();
}

pub fn read_file_diffs(events: &[RunEvent]) -> DiffsOfCalls {
    let mut diffs_of_calls = DiffsOfCalls::new();
    for line in log_lines(events) {
        if let Some(output) = line.tool_output {
            diffs_of_calls.insert(output.call_id, output.file_diffs);
        }
    }
    diffs_of_calls
}

pub fn finish_and_read_diffs(
    agent: &mut ScriptedAgent,
) -> TestResult<DiffsOfCalls> {
    agent.finish();
    let (_outcome, events) = agent.run_quietly()?;
    Ok(read_file_diffs(&events))
}
