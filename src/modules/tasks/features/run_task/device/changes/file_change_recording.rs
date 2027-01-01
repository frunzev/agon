use std::collections::BTreeMap;

use super::task_files::{TaskFile, TaskFiles};
use crate::agents::{AgentEvent, FileDiff, ToolAnswer, ToolCall, ToolOutput};
use crate::tasks::features::run_task::log_file_comparison_failure;

pub type FilesOfCalls = BTreeMap<String, Vec<String>>;

pub async fn attach_file_diffs(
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
    let files: Vec<TaskFile> = paths
        .iter()
        .filter_map(|path| task_files.locate(path))
        .collect();
    if files.is_empty() {
        return Vec::new();
    }
    task_files.bring_back(&files).await;
    let mut file_diffs = Vec::new();
    for file in files {
        match task_files.versions.describe_change(&file).await {
            Ok(Some(file_diff)) => file_diffs.push(file_diff),
            Ok(None) => {}
            Err(problem) => log_file_comparison_failure(&problem),
        }
    }
    file_diffs
}
