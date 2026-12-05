use std::fs;
use std::path::{Path, PathBuf};

use crate::fleet::Fleet;
use crate::fleet_text::describe;
use crate::fleet_work::CLAIM_LIMIT;
use crate::waiting::wait_for;

const STARTS_FOLDER_NAME: &str = "starts";
const FOLDER_RECORD_EXTENSION: &str = "folder";
const STATUS_RECORD_EXTENSION: &str = "status";

pub fn wait_for_saved_unfinished_work(
    fleet: &Fleet,
    run_id: &str,
    step_name: &str,
) -> Result<(), String> {
    wait_for(
        CLAIM_LIMIT,
        "the app server to hold the unfinished work",
        || {
            let state = fleet.server.read_stored_state()?;
            for record in state.runs.values() {
                let shown = serde_json::to_value(record).map_err(describe)?;
                if shown["run"]["id"] != run_id {
                    continue;
                }
                let saved =
                    shown["unfinished_work"][step_name].as_array().cloned();
                let is_saved = saved.is_some_and(|saved| !saved.is_empty());
                return Ok(is_saved.then_some(()));
            }
            Ok(None)
        },
    )
}

#[derive(Debug)]
struct AgentStart {
    folder: PathBuf,
    status: String,
}

fn read_agent_starts(
    records: &Path,
    agent_key: &str,
) -> Result<Vec<AgentStart>, String> {
    let starts_folder = records.join(agent_key).join(STARTS_FOLDER_NAME);
    let mut starts = Vec::new();
    let Ok(entries) = fs::read_dir(&starts_folder) else {
        return Ok(starts);
    };
    for entry in entries {
        let folder_record = entry.map_err(describe)?.path();
        let extension =
            folder_record.extension().and_then(|text| text.to_str());
        if extension != Some(FOLDER_RECORD_EXTENSION) {
            continue;
        }
        let folder_text =
            fs::read_to_string(&folder_record).map_err(describe)?;
        let status_record =
            folder_record.with_extension(STATUS_RECORD_EXTENSION);
        let status = fs::read_to_string(status_record).map_err(describe)?;
        let folder = PathBuf::from(folder_text.trim());
        starts.push(AgentStart { folder, status });
    }
    Ok(starts)
}

fn find_start_under(
    records: &Path,
    agent_key: &str,
    runner_data: &Path,
) -> Result<Option<AgentStart>, String> {
    let runner_data = runner_data.canonicalize().map_err(describe)?;
    for start in read_agent_starts(records, agent_key)? {
        let folder = start.folder.canonicalize().map_err(describe)?;
        if folder.starts_with(&runner_data) {
            return Ok(Some(start));
        }
    }
    Ok(None)
}

fn read_changed_text(folder: &Path, changed_path: &str) -> Option<String> {
    let entries = fs::read_dir(folder).ok()?;
    for entry in entries.flatten() {
        let candidate = entry.path().join(changed_path);
        if let Ok(changed_text) = fs::read_to_string(candidate) {
            return Some(changed_text);
        }
    }
    None
}

pub fn check_agent_started_with_change(
    records: &Path,
    agent_key: &str,
    runner_data: &Path,
    change: (&str, &str),
) -> Result<(), String> {
    let (changed_path, changed_text) = change;
    let start = wait_for(CLAIM_LIMIT, "the agent to start", || {
        find_start_under(records, agent_key, runner_data)
    })?;
    if !start.status.contains(changed_path) {
        return Err(format!("the agent started with {:?}", start.status));
    }
    let found_text = read_changed_text(&start.folder, changed_path);
    let expected_text = format!("{changed_text}\n");
    if found_text.as_deref() != Some(expected_text.as_str()) {
        return Err(format!("{changed_path} lacks the earlier change"));
    }
    Ok(())
}
