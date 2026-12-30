use std::collections::{BTreeMap, BTreeSet};

use agon_shared::answering::ServerError;
use agon_shared::encryption::split_hidden_part;
use agon_shared::ids::{DeviceId, RunId, TaskId, generate_uuid};
use chrono::{DateTime, Utc};

use super::task_access::describe_task_kind;
use super::task_places::{
    find_task_project, require_workflow_in_task_workspace,
};
use super::work_removal::has_unfinished_run;
use crate::devices::{RunRecord, StoredState};
use crate::projects::Project;
use crate::tasks::shared::{
    Run, RunStatus, Task, TaskDoer, TaskStatus, create_run, is_run_finished,
    settle_waiting_steps,
};
use crate::workflows::{
    SignatureState, Workflow, read_stored_signature_state, signed_workflow,
};

const FIRST_RUN_NUMBER: u32 = 1;
const DETAIL_SEPARATOR: &str = " · ";
const ADDRESS_PART_SEPARATOR: char = '/';

pub fn start_run(
    state: &mut StoredState,
    task_id: TaskId,
    started_by: &DeviceId,
    now: DateTime<Utc>,
) -> Result<Run, ServerError> {
    let task = state
        .tasks
        .get(&task_id)
        .ok_or(ServerError::NotFound("the task"))?;
    refuse_second_active_run(state, task)?;
    let workflow = match &task.doer {
        TaskDoer::OneAgent(_) => None,
        TaskDoer::Workflow { workflow_id } => {
            let signed_version = signed_workflow(state, *workflow_id)?;
            require_workflow_in_task_workspace(state, task, signed_version)?;
            Some(signed_version)
        }
    };
    let number = next_run_number(state, task_id);
    let fresh_run = create_run(
        task,
        workflow,
        number,
        RunId(generate_uuid()),
        started_by.clone(),
        now,
    )?;
    let created_run = Run {
        worktree_branch: find_kept_branch(state, task),
        ..fresh_run
    };
    let run = match workflow {
        Some(workflow) => settle_waiting_steps(&created_run, workflow, now),
        None => created_run,
    };

    let record = RunRecord {
        run: run.clone(),
        pinned_steps: BTreeMap::new(),
        lost_runners: BTreeSet::new(),
        follow_ups: BTreeMap::new(),
        step_sessions: BTreeMap::new(),
        started_workflow: workflow.cloned(),
        unfinished_work: BTreeMap::new(),
        run_tokens: BTreeMap::new(),
        received_batches: Vec::new(),
    };
    state.runs.insert(run.id, record);
    sync_task_status(state, task_id);
    Ok(run)
}

pub fn refuse_second_active_run(
    state: &StoredState,
    task: &Task,
) -> Result<(), ServerError> {
    let task_ids = BTreeSet::from([task.id]);
    if has_unfinished_run(state, &task_ids) {
        let kind = describe_task_kind(task);
        return Err(ServerError::Conflict(format!(
            "the {kind} is already running"
        )));
    }
    Ok(())
}

pub fn refuse_retrying_older_run(
    state: &StoredState,
    task: &Task,
    run: &Run,
) -> Result<(), ServerError> {
    if !is_latest_run(state, run) {
        let kind = describe_task_kind(task);
        return Err(ServerError::Conflict(format!(
            "only the latest run of the {kind} can be retried"
        )));
    }
    Ok(())
}

pub fn refuse_unsigned_workflow(
    state: &StoredState,
    record: &RunRecord,
) -> Result<(), ServerError> {
    let Some(workflow) = &record.started_workflow else {
        return Ok(());
    };
    let signature_state = read_stored_signature_state(state, workflow);
    if signature_state != SignatureState::Signed {
        return Err(ServerError::Conflict(format!(
            "the workflow {} is not signed",
            workflow.name
        )));
    }
    Ok(())
}

pub fn is_latest_run(state: &StoredState, run: &Run) -> bool {
    find_latest_run_number(state, run.task_id) == Some(run.number)
}

pub fn has_other_active_run(state: &StoredState, run: &Run) -> bool {
    state.runs.values().any(|record| {
        let other_run = &record.run;
        let is_same_task = other_run.task_id == run.task_id;
        let is_other = other_run.id != run.id;
        is_same_task && is_other && !is_run_finished(other_run.status)
    })
}

pub fn sync_task_status(state: &mut StoredState, task_id: TaskId) {
    let latest_status = find_latest_run(state, task_id).map(|run| run.status);
    let task = state.tasks.get_mut(&task_id);
    if let (Some(run_status), Some(task)) = (latest_status, task) {
        task.status = task_status_for(run_status);
    }
}

pub fn run_workflow<'state>(
    state: &'state StoredState,
    task: &Task,
) -> Option<&'state Workflow> {
    let TaskDoer::Workflow { workflow_id } = &task.doer else {
        return None;
    };
    state
        .workflows
        .get(workflow_id)
        .and_then(|record| record.last_signed.as_ref())
}

pub fn find_run_workflow<'found>(
    state: &'found StoredState,
    record: &'found RunRecord,
) -> Option<&'found Workflow> {
    if let Some(started_workflow) = &record.started_workflow {
        return Some(started_workflow);
    }
    let task = state.tasks.get(&record.run.task_id)?;
    run_workflow(state, task)
}

pub fn settle_run_record(
    state: &StoredState,
    record: RunRecord,
    now: DateTime<Utc>,
) -> RunRecord {
    let Some(workflow) = find_run_workflow(state, &record) else {
        return record;
    };
    let run = settle_waiting_steps(&record.run, workflow, now);
    RunRecord { run, ..record }
}

pub fn describe_run_detail(state: &StoredState, run: &Run) -> String {
    let project = find_run_project(state, run);
    let place = project.map_or_else(String::new, describe_project_place);
    format!("{}{DETAIL_SEPARATOR}{place}", describe_run(state, run))
}

fn find_run_project<'state>(
    state: &'state StoredState,
    run: &Run,
) -> Option<&'state Project> {
    let task = state.tasks.get(&run.task_id)?;
    find_task_project(state, task).ok()?
}

fn describe_project_place(project: &Project) -> String {
    let Some(repository) = project.repositories.first() else {
        return project.name.clone();
    };
    let (_folder_owner, place) = split_hidden_part(&repository.address);
    let owner_and_name = place
        .split_once(ADDRESS_PART_SEPARATOR)
        .map_or(place, |(_host, rest)| rest);
    owner_and_name.to_owned()
}

pub fn describe_run(state: &StoredState, run: &Run) -> String {
    let task = state.tasks.get(&run.task_id);
    let workflow = task.and_then(|task| run_workflow(state, task));
    let name = match (workflow, task) {
        (Some(workflow), _) => workflow.name.clone(),
        (None, Some(task)) => task.title.clone(),
        (None, None) => run.id.0.to_string(),
    };
    format!("{name} #{}", run.number)
}

fn find_latest_run(state: &StoredState, task_id: TaskId) -> Option<&Run> {
    state
        .runs
        .values()
        .map(|record| &record.run)
        .filter(|run| run.task_id == task_id)
        .max_by_key(|run| run.number)
}

fn find_kept_branch(state: &StoredState, task: &Task) -> Option<String> {
    if task.schedule.is_some() {
        return None;
    }
    find_latest_run(state, task.id)?.worktree_branch.clone()
}

fn find_latest_run_number(
    state: &StoredState,
    task_id: TaskId,
) -> Option<u32> {
    find_latest_run(state, task_id).map(|run| run.number)
}

fn next_run_number(state: &StoredState, task_id: TaskId) -> u32 {
    let latest_number = find_latest_run_number(state, task_id);
    latest_number.map_or(FIRST_RUN_NUMBER, |number| {
        number.saturating_add(FIRST_RUN_NUMBER)
    })
}

fn task_status_for(run_status: RunStatus) -> TaskStatus {
    match run_status {
        RunStatus::Queued | RunStatus::Running => TaskStatus::Running,
        RunStatus::WaitingForApproval => TaskStatus::WaitingForApproval,
        RunStatus::Failed => TaskStatus::Failed,
        RunStatus::Cancelled => TaskStatus::ToDo,
        RunStatus::Done => TaskStatus::Done,
    }
}
