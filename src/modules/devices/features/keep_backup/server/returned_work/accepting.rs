use std::collections::BTreeMap;

use agon_shared::answering::ServerError;
use agon_shared::changes::{Change, ChangeTopic};
use agon_shared::ids::{DeviceId, RunId};
use serde::Serialize;

use super::entries::{ReturnWorkAnswer, ReturnWorkRequest, ReturnedEntry};
use super::entry_standing::{EntryStanding, compare_entry};
use crate::devices::shared::{
    BookMarks, EntryMarks, RunRecord, StoredState, append_notification,
    list_workspaces, name_device, without_tokens,
};
use crate::tasks::{TaskPlace, withdraw_ended_tokens};
use crate::workspaces::{
    WorkspaceState, take_returned_access, take_returned_workspace,
};

const NOTHING_IS_AWAITED: &str =
    "no work of this app server is awaited any more";
const RETURNED_TOPICS: [ChangeTopic; 8] = [
    ChangeTopic::Devices,
    ChangeTopic::Workspaces,
    ChangeTopic::Projects,
    ChangeTopic::Skills,
    ChangeTopic::Rules,
    ChangeTopic::Workflows,
    ChangeTopic::Tasks,
    ChangeTopic::Approvals,
];

pub fn accept_returned_work(
    state: &mut StoredState,
    caller_id: &DeviceId,
    request: ReturnWorkRequest,
) -> Result<Change<ReturnWorkAnswer>, ServerError> {
    let member = state
        .server_group
        .find_member_of_device(caller_id)
        .ok_or(ServerError::NotFound("the app server's membership"))?;
    let server_id = member.membership.server_id.clone();
    let position = state
        .takeover_points
        .iter()
        .position(|point| {
            point.left_server_id == server_id
                && point.left_term == request.left_term
        })
        .ok_or_else(|| ServerError::Conflict(NOTHING_IS_AWAITED.to_owned()))?;
    let marks = state.takeover_points[position].marks.clone();

    let mut answer = ReturnWorkAnswer::default();
    for entry in request.entries {
        if accept_entry(state, caller_id, &marks, entry)? {
            answer.accepted += 1;
        } else {
            answer.refused += 1;
        }
    }
    if request.is_last {
        state.takeover_points.remove(position);
    }
    let left_behind = answer.refused.saturating_add(request.left_behind);
    if answer.accepted == 0 && left_behind == 0 {
        return Ok(Change::saved_without_record(answer));
    }
    if answer.accepted > 0 {
        for topic in RETURNED_TOPICS {
            append_notification(state, topic);
        }
    }
    let event_text = describe_return(
        name_device(state, caller_id),
        answer.accepted,
        left_behind,
    );
    Ok(Change::recorded(answer, ChangeTopic::Audit, event_text))
}

fn describe_return(
    device_name: impl std::fmt::Display,
    accepted: usize,
    left_behind: usize,
) -> String {
    let brought = format!(
        "{device_name} brought {accepted} changes that it saved while it was \
         cut off from the app server"
    );
    if left_behind == 0 {
        return brought;
    }
    format!(
        "{brought}; {left_behind} more did not fit the newer data and stay \
         in a file on {device_name}"
    )
}

fn accept_entry(
    state: &mut StoredState,
    caller_id: &DeviceId,
    marks: &EntryMarks,
    entry: ReturnedEntry,
) -> Result<bool, ServerError> {
    if has_revoked_signer(state, &entry) || !has_known_place(state, &entry) {
        return Ok(false);
    }
    match entry {
        ReturnedEntry::Workspace(workspace) => {
            let known = list_workspaces(state);
            let earlier_mark = marks.workspaces.get(&workspace.id);
            let held = known.get(&workspace.id);
            let standing = compare_entry(earlier_mark, &workspace, held)?;
            Ok(standing == EntryStanding::ChangedOnlyHere
                && take_returned_workspace(state, caller_id, *workspace))
        }
        ReturnedEntry::Access(access) => Ok(take_returned_access(
            state,
            caller_id,
            &marks.access,
            &access,
        )),
        ReturnedEntry::Project(project) => {
            place(&marks.projects, &mut state.projects, project.id, *project)
        }
        ReturnedEntry::Skill(skill) => {
            place(&marks.skills, &mut state.skills, skill.id, *skill)
        }
        ReturnedEntry::Rule(rule) => {
            place(&marks.rules, &mut state.rules, rule.id, *rule)
        }
        ReturnedEntry::Workflow(record) => place(
            &marks.workflows,
            &mut state.workflows,
            record.current.id,
            *record,
        ),
        ReturnedEntry::Task(task) => {
            place(&marks.tasks, &mut state.tasks, task.id, *task)
        }
        ReturnedEntry::Run(record) => {
            place_run(&marks.runs, &mut state.runs, &record)
        }
        ReturnedEntry::Approval(approval) => place(
            &marks.approvals,
            &mut state.approvals,
            approval.id,
            *approval,
        ),
        ReturnedEntry::JobMark { task_id, marked_at } => {
            place(&marks.job_marks, &mut state.job_marks, task_id, marked_at)
        }
        ReturnedEntry::Reviews {
            project_id,
            reviews,
        } => place(
            &marks.requirement_reviews,
            &mut state.requirement_reviews,
            project_id,
            reviews,
        ),
    }
}

fn place<Id: Ord, Entry: Serialize>(
    marks: &BookMarks<Id>,
    book: &mut BTreeMap<Id, Entry>,
    id: Id,
    entry: Entry,
) -> Result<bool, ServerError> {
    let standing = compare_entry(marks.get(&id), &entry, book.get(&id))?;
    if standing == EntryStanding::ChangedOnlyHere {
        book.insert(id, entry);
    }
    Ok(standing != EntryStanding::ChangedOnBothSides)
}

fn place_run(
    marks: &BookMarks<RunId>,
    runs: &mut BTreeMap<RunId, RunRecord>,
    offered: &RunRecord,
) -> Result<bool, ServerError> {
    let run_id = offered.run.id;
    let held = runs.get(&run_id);
    let returned = without_tokens(offered);
    let held_without_tokens = held.map(without_tokens);
    let standing = compare_entry(
        marks.get(&run_id),
        &returned,
        held_without_tokens.as_ref(),
    )?;
    if standing == EntryStanding::ChangedOnlyHere {
        let run_tokens = held
            .map_or_else(BTreeMap::new, |record| record.run_tokens.clone());
        let mut record = RunRecord {
            run_tokens,
            ..returned
        };
        withdraw_ended_tokens(&mut record);
        runs.insert(run_id, record);
    }
    Ok(standing != EntryStanding::ChangedOnBothSides)
}

fn has_revoked_signer(state: &StoredState, entry: &ReturnedEntry) -> bool {
    entry.list_signers().into_iter().any(|signer_id| {
        state
            .devices
            .get(signer_id)
            .is_some_and(|signer| signer.revoked)
    })
}

fn has_known_place(state: &StoredState, entry: &ReturnedEntry) -> bool {
    let book = state.workspace_book();
    match entry {
        ReturnedEntry::Project(project) => book.contains(project.workspace_id),
        ReturnedEntry::Task(task) => match task.place {
            TaskPlace::InProject { project_id } => {
                state.projects.contains_key(&project_id)
            }
            TaskPlace::InWorkspace { workspace_id } => {
                book.contains(workspace_id)
            }
        },
        ReturnedEntry::Run(record) => {
            state.tasks.contains_key(&record.run.task_id)
        }
        ReturnedEntry::Approval(approval) => approval
            .run_id
            .is_none_or(|run_id| state.runs.contains_key(&run_id)),
        ReturnedEntry::JobMark { task_id, .. } => {
            state.tasks.contains_key(task_id)
        }
        ReturnedEntry::Reviews { project_id, .. } => {
            state.projects.contains_key(project_id)
        }
        ReturnedEntry::Workspace(_)
        | ReturnedEntry::Access(_)
        | ReturnedEntry::Skill(_)
        | ReturnedEntry::Rule(_)
        | ReturnedEntry::Workflow(_) => true,
    }
}
