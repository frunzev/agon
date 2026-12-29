use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use orchestration_api::updates::ChangeTopic;
use orchestration_api::work::SendChatMessageRequest;
use orchestration_core::identifiers::{DeviceId, RunId, TaskId};
use orchestration_core::run::{ChatAuthor, Run};
use orchestration_core::task::TaskDoer;
use uuid::Uuid;

use crate::authentication::{AuthenticatedDevice, SignedRequest};
use crate::change::Change;
use crate::error::ServerError;
use crate::extractors::{PathValue, parse_json_body};
use crate::follow_ups::append_chat_message;
use crate::message_choices::find_new_agent;
use crate::run_changes::{cancel_run_record, retry_run_record};
use crate::run_starts::{
    describe_run, describe_run_detail, refuse_retrying_older_run,
    refuse_second_active_run, settle_run_record, start_run, sync_task_status,
};
use crate::run_tokens::withdraw_ended_tokens;
use crate::run_workspaces::works_on_run;
use crate::server::SharedServer;
use crate::stored_state::{RunRecord, StoredState};
use crate::tasks::require_task_access;
use crate::withdrawn_requests::withdraw_forsaken_requests;

const UNKNOWN_RUN: &str = "the run";

type StoredRunChange = fn(
    &mut StoredState,
    RunId,
    DateTime<Utc>,
) -> Result<Change<Run>, ServerError>;

pub async fn list_runs(
    State(server): State<SharedServer>,
    request: SignedRequest,
) -> Result<Json<Vec<Run>>, ServerError> {
    let caller = &request.caller;
    let mut runs =
        server.read(|state| Ok(visible_runs(state, caller, None)))?;
    for run in &mut runs {
        run.log.clear();
        run.chat.clear();
    }
    Ok(Json(runs))
}

pub async fn list_task_runs(
    State(server): State<SharedServer>,
    PathValue(task_uuid): PathValue<Uuid>,
    request: SignedRequest,
) -> Result<Json<Vec<Run>>, ServerError> {
    let caller = &request.caller;
    let task_id = Some(TaskId(task_uuid));
    let runs =
        server.read(|state| Ok(visible_runs(state, caller, task_id)))?;
    Ok(Json(runs))
}

pub async fn show_run(
    State(server): State<SharedServer>,
    PathValue(run_uuid): PathValue<Uuid>,
    request: SignedRequest,
) -> Result<Json<Run>, ServerError> {
    let caller = &request.caller;
    let run_id = RunId(run_uuid);
    let run = server.read(|state| read_visible_run(state, caller, run_id))?;
    Ok(Json(run))
}

pub async fn start_task_run(
    State(server): State<SharedServer>,
    PathValue(task_uuid): PathValue<Uuid>,
    request: SignedRequest,
) -> Result<(StatusCode, Json<Run>), ServerError> {
    request.caller.require_client()?;
    let task_id = TaskId(task_uuid);
    let caller_id = &request.caller.device_id;
    let run = server.apply(caller_id, |state, now| {
        start_requested_run(state, task_id, caller_id, now)
    })?;
    Ok((StatusCode::CREATED, Json(run)))
}

pub async fn cancel_run(
    State(server): State<SharedServer>,
    PathValue(run_uuid): PathValue<Uuid>,
    request: SignedRequest,
) -> Result<Json<Run>, ServerError> {
    change_client_run(&server, &request, run_uuid, cancel_stored_run)
}

pub async fn retry_run(
    State(server): State<SharedServer>,
    PathValue(run_uuid): PathValue<Uuid>,
    request: SignedRequest,
) -> Result<Json<Run>, ServerError> {
    change_client_run(&server, &request, run_uuid, retry_stored_run)
}

pub async fn send_chat_message(
    State(server): State<SharedServer>,
    PathValue(run_uuid): PathValue<Uuid>,
    request: SignedRequest,
) -> Result<Json<Run>, ServerError> {
    request.caller.require_client()?;
    let message_request: SendChatMessageRequest =
        parse_json_body(&request.body)?;
    let run_id = RunId(run_uuid);
    let caller_id = &request.caller.device_id;
    let run = server.apply(caller_id, |state, now| {
        let record = find_run(state, run_id)?;
        require_run_access(state, caller_id, record)?;
        send_person_message(state, run_id, &message_request, now)
    })?;
    Ok(Json(run))
}

fn change_client_run(
    server: &SharedServer,
    request: &SignedRequest,
    run_uuid: Uuid,
    change: StoredRunChange,
) -> Result<Json<Run>, ServerError> {
    request.caller.require_client()?;
    let run_id = RunId(run_uuid);
    let caller_id = &request.caller.device_id;
    let run = server.apply(caller_id, |state, now| {
        require_run_access(state, caller_id, find_run(state, run_id)?)?;
        change(state, run_id, now)
    })?;
    Ok(Json(run))
}

pub fn find_run(
    state: &StoredState,
    run_id: RunId,
) -> Result<&RunRecord, ServerError> {
    state
        .runs
        .get(&run_id)
        .ok_or(ServerError::NotFound(UNKNOWN_RUN))
}

pub fn holds_step(run: &Run, runner_id: &DeviceId) -> bool {
    run.steps
        .iter()
        .any(|step| step.runner.as_ref() == Some(runner_id))
}

fn read_visible_run(
    state: &StoredState,
    caller: &AuthenticatedDevice,
    run_id: RunId,
) -> Result<Run, ServerError> {
    let record = find_run(state, run_id)?;
    if !can_see_run(state, caller, record) {
        return Err(ServerError::Forbidden(
            "the run belongs to another runner or workspace",
        ));
    }
    Ok(record.run.clone())
}

fn can_see_run(
    state: &StoredState,
    caller: &AuthenticatedDevice,
    record: &RunRecord,
) -> bool {
    let caller_id = &caller.device_id;
    let is_own_work = works_on_run(state, record, caller_id);
    let is_client_with_access = caller.is_client()
        && require_run_access(state, caller_id, record).is_ok();
    is_own_work || is_client_with_access
}

pub fn require_run_access(
    state: &StoredState,
    caller_id: &DeviceId,
    record: &RunRecord,
) -> Result<(), ServerError> {
    let task = state
        .tasks
        .get(&record.run.task_id)
        .ok_or(ServerError::NotFound("the task"))?;
    require_task_access(state, caller_id, task)
}

fn visible_runs(
    state: &StoredState,
    caller: &AuthenticatedDevice,
    task_id: Option<TaskId>,
) -> Vec<Run> {
    let mut runs: Vec<Run> = state
        .runs
        .values()
        .filter(|record| can_see_run(state, caller, record))
        .filter(|record| task_id.is_none_or(|id| record.run.task_id == id))
        .map(|record| record.run.clone())
        .collect();
    runs.sort_by_key(|run| (run.started_at, run.id));
    runs
}

fn start_requested_run(
    state: &mut StoredState,
    task_id: TaskId,
    caller_id: &DeviceId,
    now: DateTime<Utc>,
) -> Result<Change<Run>, ServerError> {
    let task = state
        .tasks
        .get(&task_id)
        .ok_or(ServerError::NotFound("the task"))?;
    require_task_access(state, caller_id, task)?;
    let run = start_run(state, task_id, caller_id, now)?;
    let event_text = format!("Started {}", describe_run(state, &run));
    let detail = describe_run_detail(state, &run);
    let topic = ChangeTopic::Run { run_id: run.id };
    Ok(Change::recorded_with_detail(run, topic, event_text, detail))
}

fn cancel_stored_run(
    state: &mut StoredState,
    run_id: RunId,
    now: DateTime<Utc>,
) -> Result<Change<Run>, ServerError> {
    let cancelled = cancel_run_record(find_run(state, run_id)?, now)?;
    Ok(store_changed_run(state, cancelled, "Cancelled"))
}

fn retry_stored_run(
    state: &mut StoredState,
    run_id: RunId,
    now: DateTime<Utc>,
) -> Result<Change<Run>, ServerError> {
    let retried = retry_run_record(find_run(state, run_id)?)?;
    let task = state
        .tasks
        .get(&retried.run.task_id)
        .ok_or(ServerError::NotFound("the task"))?;
    refuse_second_active_run(state, task)?;
    refuse_retrying_older_run(state, task, &retried.run)?;
    let settled = settle_run_record(state, retried, now);
    Ok(store_changed_run(state, settled, "Retried"))
}

pub fn store_changed_run(
    state: &mut StoredState,
    mut changed: RunRecord,
    event_prefix: &str,
) -> Change<Run> {
    withdraw_ended_tokens(&mut changed);
    withdraw_forsaken_requests(state, &changed);
    let run = changed.run.clone();
    let run_id = run.id;
    state.runs.insert(run_id, changed);
    sync_task_status(state, run.task_id);
    let event_text = format!("{event_prefix} {}", describe_run(state, &run));
    let detail = describe_run_detail(state, &run);
    let topic = ChangeTopic::Run { run_id };
    Change::recorded_with_detail(run, topic, event_text, detail)
}

fn send_person_message(
    state: &mut StoredState,
    run_id: RunId,
    request: &SendChatMessageRequest,
    now: DateTime<Utc>,
) -> Result<Change<Run>, ServerError> {
    if request.message.author != ChatAuthor::You {
        return Err(ServerError::Invalid(
            "a sent message must come from the person".to_owned(),
        ));
    }
    let record = find_run(state, run_id)?;
    let message = &request.message;
    let new_agent = find_new_agent(state, record, message)?.cloned();
    let changed = append_chat_message(state, record, message, now)?;
    let task = state.tasks.get_mut(&changed.run.task_id);
    if let (Some(choice), Some(task)) = (new_agent, task) {
        task.doer = TaskDoer::OneAgent(choice);
    }
    Ok(store_changed_run(state, changed, "Sent a message to"))
}
