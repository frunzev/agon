use std::collections::BTreeMap;

use agon_shared::answering::ServerError;
use chrono::{DateTime, Utc};

use super::agent_handovers::hand_run_over;
use super::message_choices::find_new_agent;
use super::run_changes::{reopen_run, requeue_step, retry_run_record};
use super::run_starts::{
    has_other_active_run, is_latest_run, settle_run_record,
};
use super::step_sessions::count_heard_messages;
use crate::devices::{RunRecord, StoredState};
use crate::tasks::shared::{
    ChatAuthor, ChatMessage, FollowUp, Run, RunStep, StepStatus,
    is_run_finished, is_run_stopped,
};

const NEWER_RUN: &str = "a newer run took over, so write your message there";

pub fn append_chat_message(
    state: &StoredState,
    record: RunRecord,
    message: &ChatMessage,
    now: DateTime<Utc>,
) -> Result<RunRecord, ServerError> {
    let new_agent = find_new_agent(state, &record, message)?;
    let wakes_the_run = message.author == ChatAuthor::You
        && is_run_finished(record.run.status);
    let mut changed = match new_agent {
        Some(choice) => hand_run_over(state, &record, choice, now)?,
        None if wakes_the_run => {
            let named_step = message.for_step.as_deref();
            wake_run(state, &record, named_step, now)?
        }
        None => record,
    };
    changed.run.chat.push(message.clone());
    Ok(changed)
}

pub fn wake_run(
    state: &StoredState,
    record: &RunRecord,
    named_step: Option<&str>,
    now: DateTime<Utc>,
) -> Result<RunRecord, ServerError> {
    let run = &record.run;
    if !is_latest_run(state, run) || has_other_active_run(state, run) {
        return Err(ServerError::Conflict(NEWER_RUN.to_owned()));
    }

    if is_run_stopped(run.status) {
        let mut woken = retry_run_record(record)?;
        for step in list_stopped_agent_steps(record) {
            woken = queue_follow_up(&woken, step);
        }
        return Ok(settle_run_record(state, woken, now));
    }
    let reader = find_reading_step(&run.steps, named_step);
    let woken = reader.map(|step| queue_follow_up(record, step));
    Ok(woken.unwrap_or_else(|| record.clone()))
}

fn list_stopped_agent_steps(record: &RunRecord) -> Vec<&RunStep> {
    let mut claimed_steps = Vec::new();
    for step in &record.run.steps {
        if step.status != StepStatus::Done && step.runner.is_some() {
            claimed_steps.push(step);
        }
    }
    let last_started = claimed_steps
        .iter()
        .filter(|step| step.started_at.is_some())
        .max_by_key(|step| {
            (step.status == StepStatus::Failed, step.started_at)
        })
        .copied();
    claimed_steps.retain(|step| {
        let has_own_session = record.step_sessions.contains_key(&step.name);
        has_own_session || last_started == Some(*step)
    });
    claimed_steps
}

pub fn find_reading_step<'steps>(
    steps: &'steps [RunStep],
    named_step: Option<&str>,
) -> Option<&'steps RunStep> {
    let named = named_step
        .and_then(|name| steps.iter().find(|step| step.name == name));
    match named {
        Some(step) => step.runner.is_some().then_some(step),
        None => find_last_agent_step(steps),
    }
}

pub fn find_last_agent_step(steps: &[RunStep]) -> Option<&RunStep> {
    steps
        .iter()
        .filter(|step| step.runner.is_some())
        .max_by_key(|step| step.started_at)
}

pub fn forget_conversations_of_earlier_rounds(
    earlier_run: &Run,
    record: &mut RunRecord,
) {
    for (earlier, step) in earlier_run.steps.iter().zip(&record.run.steps) {
        if step.earlier_rounds.len() > earlier.earlier_rounds.len() {
            record.follow_ups.remove(&step.name);
            record.step_sessions.remove(&step.name);
        }
    }
}

pub fn queue_follow_up(
    record: &RunRecord,
    follow_up_step: &RunStep,
) -> RunRecord {
    let step_name = &follow_up_step.name;
    let follow_up = FollowUp {
        answered_user_messages: count_heard_messages(record, step_name),
    };
    let mut follow_ups = record.follow_ups.clone();
    follow_ups.insert(step_name.clone(), follow_up);

    let mut pinned_steps = record.pinned_steps.clone();
    if let Some(session_holder) = &follow_up_step.runner {
        pinned_steps.insert(step_name.clone(), session_holder.clone());
    }

    let mut steps = Vec::new();
    for step in &record.run.steps {
        if &step.name == step_name {
            steps.push(requeue_step(step));
        } else {
            steps.push(step.clone());
        }
    }
    RunRecord {
        run: reopen_run(&record.run, steps),
        pinned_steps,
        follow_ups,
        run_tokens: BTreeMap::new(),
        ..record.clone()
    }
}
