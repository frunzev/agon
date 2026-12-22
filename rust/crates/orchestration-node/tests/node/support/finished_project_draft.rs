use serde_json::Value;

use super::drafting_desk::DraftingDesk;
use super::item_drafting_desk::{
    StartedItemDraft, drafted_project_answer, finish_item_draft,
    start_item_draft,
};

pub fn finish_project_draft(
    desk: &DraftingDesk,
    command: &Value,
    agent_address: &str,
) -> Result<StartedItemDraft, String> {
    let draft = start_item_draft(desk, command)?;
    let answer = drafted_project_answer(agent_address).to_string();
    finish_item_draft(desk, &draft, &answer)?;
    Ok(draft)
}
