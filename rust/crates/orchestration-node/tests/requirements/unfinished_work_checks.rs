use std::fs;
use std::path::Path;

use crate::agent_starts::wait_for_start_under;
use crate::fleet::Fleet;
use crate::fleet_text::describe;
use crate::fleet_work::CLAIM_LIMIT;
use crate::waiting::wait_for;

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
    let start = wait_for_start_under(records, agent_key, runner_data)?;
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
