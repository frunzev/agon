use chrono::{DateTime, Utc};
use orchestration_api::work::RunEvent;
use orchestration_core::attached_files::write_attached_file;
use orchestration_core::run::{ChatAuthor, LogLine};
use orchestration_hub::agent_event::AgentEvent;
use orchestration_hub::agent_log::AgentLogLine;

use crate::run_events::{chat_appended, messages_read};

pub(crate) fn describe_relayed_events(
    step_name: &str,
    agent_log_lines: Vec<AgentLogLine>,
    agent_events: &[AgentEvent],
    answered_messages: usize,
    at: DateTime<Utc>,
) -> Vec<RunEvent> {
    let mut run_events = Vec::new();
    for agent_log_line in agent_log_lines {
        let log_line = LogLine {
            at,
            step_name: step_name.to_string(),
            text: agent_log_line.text,
            is_error: agent_log_line.is_error,
            tool_call: agent_log_line.tool_call,
            tool_output: agent_log_line.tool_output,
        };
        run_events.push(RunEvent::LogAppended { line: log_line });
    }

    for agent_event in agent_events {
        match agent_event {
            AgentEvent::Said(text) => {
                run_events.push(chat_appended(ChatAuthor::Agent, text, at));
            }
            AgentEvent::AttachedFile(file) => {
                let sent = write_attached_file(file);
                run_events.push(chat_appended(ChatAuthor::Agent, &sent, at));
            }
            AgentEvent::UsedTool(tool_use) => {
                let description = &tool_use.description;
                let event = chat_appended(ChatAuthor::Tool, description, at);
                run_events.push(event);
            }
            AgentEvent::SessionStarted(session) => {
                run_events.push(RunEvent::SessionStarted {
                    session: session.clone(),
                    step_name: Some(step_name.to_owned()),
                });
                if answered_messages > 0 {
                    run_events
                        .push(messages_read(step_name, answered_messages));
                }
            }
            AgentEvent::ListedSlashCommands(commands) => {
                run_events.push(RunEvent::SlashCommandsListed {
                    step_name: step_name.to_string(),
                    commands: commands.clone(),
                });
            }
            AgentEvent::ToolAnswered(_)
            | AgentEvent::ToolFailed(_)
            | AgentEvent::ShowedPicture(_)
            | AgentEvent::Finished
            | AgentEvent::Failed(_)
            | AgentEvent::AskedForApproval(_) => {}
        }
    }
    run_events
}
