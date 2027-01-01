use std::collections::BTreeMap;

use agon_shared::answering::ServerError;
use agon_shared::files::storage_error;
use agon_shared::ids::{
    ApprovalId, DeviceId, ProjectId, RuleId, RunId, SkillId, TaskId,
    WorkflowId, WorkspaceId,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::stored_state::{RunRecord, StoredState};
use crate::devices::shared::ServerTerm;
use crate::workspaces::{AccessMarks, Workspace};

pub const MOST_TAKEOVER_POINTS: usize = 8;
const MARK_LENGTH: usize = 32;

pub type BookMarks<Id> = BTreeMap<Id, String>;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TakeoverPoint {
    pub left_term: u64,
    pub left_server_id: DeviceId,
    pub marks: EntryMarks,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct EntryMarks {
    pub access: AccessMarks,
    pub workspaces: BookMarks<WorkspaceId>,
    pub projects: BookMarks<ProjectId>,
    pub skills: BookMarks<SkillId>,
    pub rules: BookMarks<RuleId>,
    pub workflows: BookMarks<WorkflowId>,
    pub tasks: BookMarks<TaskId>,
    pub runs: BookMarks<RunId>,
    pub approvals: BookMarks<ApprovalId>,
    pub job_marks: BookMarks<TaskId>,
    pub requirement_reviews: BookMarks<ProjectId>,
}

impl EntryMarks {
    pub fn of(state: &StoredState) -> Result<Self, ServerError> {
        Ok(Self {
            access: AccessMarks::of(state),
            workspaces: mark_book(&list_workspaces(state))?,
            projects: mark_book(&state.projects)?,
            skills: mark_book(&state.skills)?,
            rules: mark_book(&state.rules)?,
            workflows: mark_book(&state.workflows)?,
            tasks: mark_book(&state.tasks)?,
            runs: mark_book(&list_runs_without_tokens(state))?,
            approvals: mark_book(&state.approvals)?,
            job_marks: mark_book(&state.job_marks)?,
            requirement_reviews: mark_book(&state.requirement_reviews)?,
        })
    }
}

pub fn note_takeover_point(
    state: &mut StoredState,
    left_term: &ServerTerm,
) -> Result<(), ServerError> {
    let point = TakeoverPoint {
        left_term: left_term.number,
        left_server_id: left_term.server_id.clone(),
        marks: EntryMarks::of(state)?,
    };
    let points = &mut state.takeover_points;
    points.retain(|kept| kept.left_server_id != point.left_server_id);
    points.push(point);
    let excess = points.len().saturating_sub(MOST_TAKEOVER_POINTS);
    points.drain(..excess);
    Ok(())
}

pub fn mark_entry(entry: &impl Serialize) -> Result<String, ServerError> {
    let entry_bytes = serde_json::to_vec(entry).map_err(storage_error)?;
    let mut mark = hex::encode(Sha256::digest(&entry_bytes));
    mark.truncate(MARK_LENGTH);
    Ok(mark)
}

pub fn list_workspaces(
    state: &StoredState,
) -> BTreeMap<WorkspaceId, Workspace> {
    state
        .workspace_book
        .list()
        .map(|workspace| (workspace.id, workspace.clone()))
        .collect()
}

pub fn list_runs_without_tokens(
    state: &StoredState,
) -> BTreeMap<RunId, RunRecord> {
    state
        .runs
        .iter()
        .map(|(run_id, record)| (*run_id, without_tokens(record)))
        .collect()
}

pub fn without_tokens(record: &RunRecord) -> RunRecord {
    RunRecord {
        run_tokens: BTreeMap::new(),
        ..record.clone()
    }
}

fn mark_book<Id: Ord + Copy, Entry: Serialize>(
    book: &BTreeMap<Id, Entry>,
) -> Result<BookMarks<Id>, ServerError> {
    let mut marks = BTreeMap::new();
    for (id, entry) in book {
        marks.insert(*id, mark_entry(entry)?);
    }
    Ok(marks)
}
