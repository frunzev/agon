use proptest::test_runner::TestCaseError;
use serde_json::Value;

use crate::support::drafting_desk::{DraftingDesk, StartedDraft};
use crate::support::test_device::fail;
use crate::work_command_properties::draft_desk::{
    drafted_answer, start_draft,
};

pub struct FinishedDraft {
    pub draft: StartedDraft,
    pub status: Value,
}

pub fn finish_named_draft(
    desk: &DraftingDesk,
    name: &str,
) -> Result<FinishedDraft, TestCaseError> {
    let draft = start_draft(desk).map_err(fail)?;
    let answer = drafted_answer(&draft, name);
    desk.finish(&draft, &answer).map_err(fail)?;

    let status = desk.status_reply(&draft);
    Ok(FinishedDraft { draft, status })
}
