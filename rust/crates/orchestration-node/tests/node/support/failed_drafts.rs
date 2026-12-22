use serde_json::Value;

use crate::support::drafting_desk::DraftingDesk;

pub const BROKEN_AGENT_REASON: &str = "the agent broke";

pub fn assert_failed_draft_left_no_run(
    desk: &DraftingDesk,
    status: &Value,
    task_id: &str,
) {
    let error = status["error"].as_str().unwrap_or_default();
    assert!(error.contains(BROKEN_AGENT_REASON), "{status}");
    assert_eq!(desk.count_task_runs(task_id), Ok(0));
}
