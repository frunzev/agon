use agon_shared::answering::{
    PathValue, ServerError, SignedRequest, parse_json_body,
};
use agon_shared::changes::{Change, ChangeTopic};
use agon_shared::content::measure_saved;
use agon_shared::ids::{DeviceId, RunId};
use axum::Json;
use axum::extract::State;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::event_changes::{Reporting, apply_run_event};
use super::received_batches::{is_batch_received, remember_batch};
use super::run_event_texts::describe_events;
use crate::devices::{SharedServer, StoredState};
use crate::tasks::features::run_task::{
    drop_oldest_lines, refuse_too_large_run,
};
use crate::tasks::shared::{
    MOST_EVENTS_AT_ONCE, Run, RunEventsRequest, describe_run,
    describe_run_detail, find_run, find_run_workflow,
    forget_conversations_of_earlier_rounds, go_on_with_unread_messages,
    is_run_runner, sync_task_status, withdraw_ended_tokens,
    withdraw_forsaken_requests,
};

const TOO_MANY_EVENTS: &str = "a runner reports fewer events at once";

pub async fn post_run_events(
    State(server): State<SharedServer>,
    PathValue(run_uuid): PathValue<Uuid>,
    request: SignedRequest,
) -> Result<Json<Run>, ServerError> {
    request.caller.require_runner()?;
    let events_request: RunEventsRequest = parse_json_body(&request.body)?;
    let run_id = RunId(run_uuid);
    let runner_id = &request.caller.device_id;
    let run = server.apply(runner_id, |state, now| {
        record_run_events(state, run_id, runner_id, &events_request, now)
    })?;
    Ok(Json(run))
}

fn record_run_events(
    state: &mut StoredState,
    run_id: RunId,
    runner_id: &DeviceId,
    request: &RunEventsRequest,
    now: DateTime<Utc>,
) -> Result<Change<Run>, ServerError> {
    let record = find_run(state, run_id)?;
    if !is_run_runner(state, record, runner_id) {
        return Err(ServerError::Forbidden(
            "the runner holds no step of this run",
        ));
    }
    if is_batch_received(record, request.batch_id) {
        return Ok(Change::unchanged(record.run.clone()));
    }

    if request.events.len() > MOST_EVENTS_AT_ONCE {
        return Err(ServerError::Invalid(TOO_MANY_EVENTS.to_owned()));
    }

    let workflow = find_run_workflow(state, record).cloned();
    let reporting = Reporting {
        state,
        workflow: workflow.as_ref(),
        runner_id,
        now,
    };
    let mut changed = record.clone();
    for event in &request.events {
        changed = apply_run_event(reporting, changed, event)?;
    }
    drop_oldest_lines(&mut changed.run.log);
    refuse_too_large_run(measure_saved(&changed))?;
    forget_conversations_of_earlier_rounds(&record.run, &mut changed);
    changed = go_on_with_unread_messages(&record.run, changed);
    withdraw_ended_tokens(&mut changed);
    withdraw_forsaken_requests(state, &changed);
    remember_batch(&mut changed, request.batch_id);
    let run = changed.run.clone();
    state.runs.insert(run_id, changed);

    sync_task_status(state, run.task_id);
    let run_label = describe_run(state, &run);
    let event_text = describe_events(&request.events, &run_label);
    let detail = describe_run_detail(state, &run);
    let topic = ChangeTopic::Run { run_id };
    Ok(Change::recorded_with_detail(run, topic, event_text, detail))
}
