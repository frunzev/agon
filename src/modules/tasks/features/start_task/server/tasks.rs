use agon_shared::answering::{
    PathValue, ServerError, SignedRequest, parse_json_body,
};
use agon_shared::changes::{Change, ChangeTopic};
use agon_shared::ids::{DeviceId, TaskId, WorkflowId};
use axum::Json;
use axum::extract::State;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::agents::{
    check_agent_choice, check_subscription_place, read_step_choice,
};
use crate::devices::{SharedServer, StoredState};
use crate::tasks::shared::{
    SaveTaskRequest, Task, TaskDoer, TaskSaved, TaskStart, TaskStatus,
    UpdateTaskRequest, describe_run_detail, describe_task_kind,
    is_saved_by_revoked, next_run_after, require_task_access,
    require_workflow_in_task_workspace, start_run,
};

pub async fn list_tasks(
    State(server): State<SharedServer>,
    request: SignedRequest,
) -> Result<Json<Vec<Task>>, ServerError> {
    let caller_id = &request.caller.device_id;
    let tasks = server.read(|state| {
        let visible_tasks = state.tasks.values().filter(|task| {
            require_task_access(state, caller_id, task).is_ok()
        });
        Ok(visible_tasks.cloned().collect())
    });
    Ok(Json(tasks?))
}

pub async fn save_task(
    State(server): State<SharedServer>,
    request: SignedRequest,
) -> Result<Json<TaskSaved>, ServerError> {
    request.caller.require_client()?;
    let save_request: SaveTaskRequest = parse_json_body(&request.body)?;
    let caller_id = &request.caller.device_id;
    let saved = server.apply(caller_id, |state, now| {
        store_task(state, caller_id, &save_request, now)
    })?;
    Ok(Json(saved))
}

pub async fn update_task(
    State(server): State<SharedServer>,
    PathValue(task_uuid): PathValue<Uuid>,
    request: SignedRequest,
) -> Result<Json<Task>, ServerError> {
    request.caller.require_client()?;
    let update_request: UpdateTaskRequest = parse_json_body(&request.body)?;
    let task_id = TaskId(task_uuid);
    let caller_id = &request.caller.device_id;
    let task = server.apply(caller_id, |state, now| {
        replace_task(state, caller_id, task_id, &update_request.task, now)
    })?;
    Ok(Json(task))
}

fn store_task(
    state: &mut StoredState,
    caller_id: &DeviceId,
    request: &SaveTaskRequest,
    now: DateTime<Utc>,
) -> Result<Change<TaskSaved>, ServerError> {
    let task = &request.task;
    check_task(state, caller_id, task, now)?;
    let earlier = state.tasks.get(&task.id);
    if let Some(earlier) = earlier {
        require_task_access(state, caller_id, earlier)?;
    }
    let status = earlier.map_or(TaskStatus::ToDo, |earlier| earlier.status);
    let stored_task = Task {
        status,
        saved_by: Some(caller_id.clone()),
        ..task.clone()
    };
    let is_counted_anew =
        earlier.is_some_and(|earlier| counts_anew(state, earlier, task));
    if is_counted_anew {
        state.job_marks.insert(task.id, now);
    }
    state.tasks.insert(task.id, stored_task);

    let run = match request.start {
        TaskStart::Now => Some(start_run(state, task.id, caller_id, now)?),
        TaskStart::Later => None,
    };
    let saved_task = state
        .tasks
        .get(&task.id)
        .ok_or(ServerError::NotFound("the task"))?
        .clone();
    let kind = describe_task_kind(task);
    let verb = if run.is_some() {
        "Saved and started"
    } else {
        "Saved"
    };
    let event_text = format!("{verb} {kind} {}", task.title);
    let detail = run.as_ref().map(|run| describe_run_detail(state, run));
    let saved = TaskSaved {
        task: saved_task,
        run,
    };
    let topic = ChangeTopic::Tasks;
    Ok(match detail {
        Some(detail) => {
            Change::recorded_with_detail(saved, topic, event_text, detail)
        }
        None => Change::recorded(saved, topic, event_text),
    })
}

fn replace_task(
    state: &mut StoredState,
    caller_id: &DeviceId,
    task_id: TaskId,
    task: &Task,
    now: DateTime<Utc>,
) -> Result<Change<Task>, ServerError> {
    let existing = state
        .tasks
        .get(&task_id)
        .ok_or(ServerError::NotFound("the task"))?;
    require_task_access(state, caller_id, existing)?;
    if task.id != task_id {
        return Err(ServerError::Invalid(
            "the task id does not match the address".to_owned(),
        ));
    }
    check_task(state, caller_id, task, now)?;

    let replaced = Task {
        status: existing.status,
        created_at: existing.created_at,
        saved_by: Some(caller_id.clone()),
        ..task.clone()
    };
    if counts_anew(state, existing, &replaced) {
        state.job_marks.insert(task_id, now);
    }
    state.tasks.insert(task_id, replaced.clone());
    let kind = describe_task_kind(&replaced);
    let event_text = format!("Changed {kind} {}", replaced.title);
    Ok(Change::recorded(replaced, ChangeTopic::Tasks, event_text))
}

fn counts_anew(state: &StoredState, earlier: &Task, saved: &Task) -> bool {
    let has_new_schedule = earlier.schedule != saved.schedule;
    has_new_schedule || is_saved_by_revoked(state, earlier)
}

fn check_task(
    state: &StoredState,
    caller_id: &DeviceId,
    task: &Task,
    now: DateTime<Utc>,
) -> Result<(), ServerError> {
    require_task_access(state, caller_id, task)?;
    if let Some(schedule) = &task.schedule {
        next_run_after(schedule, now)?;
    }
    match &task.doer {
        TaskDoer::OneAgent(choice) => {
            check_agent_choice(choice)?;
            check_subscription_place(task, choice)
        }
        TaskDoer::Workflow { workflow_id } => {
            check_task_workflow(state, task, *workflow_id)
        }
    }
}

fn check_task_workflow(
    state: &StoredState,
    task: &Task,
    workflow_id: WorkflowId,
) -> Result<(), ServerError> {
    let record = state
        .workflows
        .get(&workflow_id)
        .ok_or(ServerError::NotFound("the workflow"))?;
    require_workflow_in_task_workspace(state, task, &record.current)?;
    for choice in record.current.agents.iter().filter_map(read_step_choice) {
        check_subscription_place(task, &choice)?;
    }
    Ok(())
}
