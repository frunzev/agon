use axum::Json;
use axum::extract::State;
use chrono::{DateTime, Utc};
use orchestration_api::updates::ChangeTopic;
use orchestration_api::work::{RepositoryPatch, RunEvent, RunEventsRequest};
use orchestration_core::agent_conversation::{
    ask_question, list_slash_commands, mark_messages_read,
};
use orchestration_core::identifiers::{DeviceId, RunId};
use orchestration_core::run::{
    ChatAuthor, ChatMessage, Run, RunFailure, StepStatus,
};
use orchestration_core::run_lifecycle::{apply_step_status, is_step_finished};
use orchestration_core::run_links::record_link_change;
use orchestration_core::run_routing::advance_newly_done_steps;
use orchestration_core::step_results::record_step_result;
use uuid::Uuid;

use crate::authentication::SignedRequest;
use crate::change::Change;
use crate::error::ServerError;
use crate::extractors::{PathValue, parse_json_body};
use crate::follow_ups::{
    append_chat_message, forget_conversations_of_earlier_rounds,
};
use crate::received_batches::{is_batch_received, remember_batch};
use crate::run_event_texts::describe_events;
use crate::run_starts::{
    describe_run, describe_run_detail, find_run_workflow, sync_task_status,
};
use crate::run_tokens::withdraw_ended_tokens;
use crate::run_workspaces::is_run_runner;
use crate::runs::find_run;
use crate::server::SharedServer;
use crate::step_sessions::{keep_heard_messages, keep_own_session};
use crate::stored_state::{RunRecord, StoredState};
use crate::unread_messages::go_on_with_unread_messages;
use crate::withdrawn_requests::withdraw_forsaken_requests;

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

    let workflow = find_run_workflow(state, record).cloned();
    let mut changed = record.clone();
    for event in &request.events {
        let before = changed.run.clone();
        changed = apply_run_event(state, changed, event, runner_id, now)?;
        if let Some(workflow) = &workflow {
            changed.run = advance_newly_done_steps(
                &before,
                &changed.run,
                workflow,
                now,
            )?;
        }
    }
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

fn refuse_person_message(message: &ChatMessage) -> Result<(), ServerError> {
    if message.author == ChatAuthor::You {
        return Err(ServerError::Forbidden(
            "a runner cannot write as the person",
        ));
    }
    Ok(())
}

fn apply_run_event(
    state: &StoredState,
    mut record: RunRecord,
    event: &RunEvent,
    runner_id: &DeviceId,
    now: DateTime<Utc>,
) -> Result<RunRecord, ServerError> {
    let mut run = record.run.clone();
    let changed_run = match event {
        RunEvent::ChatAppended { message } => {
            refuse_person_message(message)?;
            return append_chat_message(state, &record, message, now);
        }
        RunEvent::UnfinishedWorkSaved { step_name, changes } => {
            require_held_step(&record.run, step_name, runner_id)?;
            return Ok(keep_step_work(record, step_name, changes));
        }
        RunEvent::StepStatusChanged { step_name, status } => {
            require_held_step(&run, step_name, runner_id)?;
            apply_step_status(&run, step_name, *status, now)?
        }
        RunEvent::LogAppended { line } => {
            run.log.push(line.clone());
            run
        }
        RunEvent::SessionStarted { session, step_name } => {
            if let Some(step_name) = step_name {
                require_held_step(&run, step_name, runner_id)?;
                record =
                    keep_own_session(record, step_name, session, runner_id);
                run.agent_session = None;
            } else {
                run.agent_session = Some(session.clone());
            }
            run
        }
        RunEvent::MessagesRead { count, step_name } => {
            if let Some(step_name) = step_name {
                require_held_step(&run, step_name, runner_id)?;
                record = keep_heard_messages(record, step_name, *count);
            }
            run.chat = mark_messages_read(&run.chat, *count, now);
            run
        }
        RunEvent::SlashCommandsListed {
            step_name,
            commands,
        } => {
            require_held_step(&run, step_name, runner_id)?;
            list_slash_commands(&run, step_name, commands)
        }
        RunEvent::QuestionAsked {
            step_name,
            question,
        } => {
            require_held_step(&run, step_name, runner_id)?;
            ask_question(&run, step_name, question, now)?
        }
        RunEvent::WorktreeCreated { branch } => {
            run.worktree_branch = Some(branch.clone());
            run
        }
        RunEvent::LinkChanged { link } => record_link_change(&run, *link, now),
        RunEvent::Failed { failure } => {
            fail_step(&run, failure, runner_id, now)?
        }
        RunEvent::StepResultRecorded {
            step_name,
            result,
            outcome,
        } => {
            require_held_step(&run, step_name, runner_id)?;
            record_step_result(&run, step_name, result, outcome.as_deref())?
        }
        RunEvent::Finished => finish_held_steps(run, runner_id, now)?,
    };
    Ok(RunRecord {
        run: changed_run,
        ..record
    })
}

fn keep_step_work(
    mut record: RunRecord,
    step_name: &str,
    changes: &[RepositoryPatch],
) -> RunRecord {
    if changes.is_empty() {
        record.unfinished_work.remove(step_name);
    } else {
        record
            .unfinished_work
            .insert(step_name.to_owned(), changes.to_vec());
    }
    record
}

fn require_held_step(
    run: &Run,
    step_name: &str,
    runner_id: &DeviceId,
) -> Result<(), ServerError> {
    let step = run.steps.iter().find(|step| step.name == step_name);
    let is_held =
        step.is_some_and(|step| step.runner.as_ref() == Some(runner_id));
    if !is_held {
        return Err(ServerError::Forbidden(
            "the runner does not hold this step",
        ));
    }
    Ok(())
}

fn fail_step(
    run: &Run,
    failure: &RunFailure,
    runner_id: &DeviceId,
    now: DateTime<Utc>,
) -> Result<Run, ServerError> {
    require_held_step(run, &failure.step_name, runner_id)?;
    let is_already_failed = run.steps.iter().any(|step| {
        step.name == failure.step_name && step.status == StepStatus::Failed
    });
    let failed_run = if is_already_failed {
        run.clone()
    } else {
        apply_step_status(run, &failure.step_name, StepStatus::Failed, now)?
    };
    let reported_failure = RunFailure {
        runner: Some(runner_id.clone()),
        ..failure.clone()
    };
    Ok(Run {
        failure: Some(reported_failure),
        ..failed_run
    })
}

fn finish_held_steps(
    run: Run,
    runner_id: &DeviceId,
    now: DateTime<Utc>,
) -> Result<Run, ServerError> {
    let unfinished_step_names: Vec<String> = run
        .steps
        .iter()
        .filter(|step| step.runner.as_ref() == Some(runner_id))
        .filter(|step| !is_step_finished(step.status))
        .map(|step| step.name.clone())
        .collect();
    let mut finished_run = run;
    for step_name in unfinished_step_names {
        finished_run = apply_step_status(
            &finished_run,
            &step_name,
            StepStatus::Done,
            now,
        )?;
    }
    Ok(finished_run)
}
