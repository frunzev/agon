use std::collections::BTreeMap;

use orchestration_core::tool_activity::{FileDiff, ToolCall, ToolOutput};
use orchestration_hub::agent_event::{AgentEvent, ToolAnswer};

use crate::runner_log::log_file_comparison_failure;
use crate::task_files::TaskFiles;

pub(crate) type FilesOfCalls = BTreeMap<String, Vec<String>>;

pub(crate) async fn attach_file_diffs(
    task_files: &TaskFiles,
    files_of_calls: &mut FilesOfCalls,
    agent_events: Vec<AgentEvent>,
) -> Vec<AgentEvent> {
    let mut completed_events = Vec::new();
    for agent_event in agent_events {
        let completed_event = match agent_event {
            AgentEvent::UsedTool(tool_use) => {
                note_changing_files(files_of_calls, &tool_use.call);
                AgentEvent::UsedTool(tool_use)
            }
            AgentEvent::ToolAnswered(answer) => {
                let call_id = &answer.output.call_id;
                let paths = files_of_calls.remove(call_id);
                let paths = paths.unwrap_or_default();
                let file_diffs = compare_files(task_files, &paths).await;
                AgentEvent::ToolAnswered(ToolAnswer {
                    output: ToolOutput {
                        file_diffs,
                        ..answer.output
                    },
                    ..answer
                })
            }
            other_event => other_event,
        };
        completed_events.push(completed_event);
    }
    completed_events
}

fn note_changing_files(files_of_calls: &mut FilesOfCalls, call: &ToolCall) {
    for change in &call.file_changes {
        let paths = files_of_calls.entry(call.call_id.clone()).or_default();
        if !paths.contains(&change.path) {
            paths.push(change.path.clone());
        }
    }
}

async fn compare_files(
    task_files: &TaskFiles,
    paths: &[String],
) -> Vec<FileDiff> {
    let mut file_diffs = Vec::new();
    for path in paths {
        let Some(file) = task_files.locate(path) else {
            continue;
        };
        match task_files.versions.describe_change(&file).await {
            Ok(Some(file_diff)) => file_diffs.push(file_diff),
            Ok(None) => {}
            Err(problem) => log_file_comparison_failure(&problem),
        }
    }
    file_diffs
}
