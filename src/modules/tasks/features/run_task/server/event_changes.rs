use std::mem;

use agon_shared::answering::ServerError;
use agon_shared::ids::DeviceId;
use chrono::{DateTime, Utc};

use crate::devices::{RunRecord, StoredState};
use crate::tasks::features::run_task::{
    fit_log_line, record_link_change, record_step_result,
};
use crate::tasks::shared::{
    ChatAuthor, ChatMessage, RepositoryPatch, Run, RunEvent, RunFailure,
    RunProblem, StepStatus, advance_newly_done_steps, append_chat_message,
    apply_step_status, ask_question, is_step_finished, keep_heard_messages,
    keep_own_session, list_slash_commands, mark_messages_read,
};
use crate::workflows::Workflow;

#[derive(Clone, Copy, Debug)]
pub struct Reporting<'request> {
    pub state: &'request StoredState,
    pub workflow: Option<&'request Workflow>,
    pub runner_id: &'request DeviceId,
    pub now: DateTime<Utc>,
}

pub fn apply_run_event(
    reporting: Reporting<'_>,
    mut record: RunRecord,
    event: &RunEvent,
) -> Result<RunRecord, ServerError> {
    let Reporting { runner_id, now, .. } = reporting;
    if let Some(step_name) = name_held_step(event) {
        require_held_step(&record.run, step_name, runner_id)?;
    }
    match event {
        RunEvent::ChatAppended { message } => {
            refuse_person_message(message)?;
            return append_chat_message(reporting.state, record, message, now);
        }
        RunEvent::UnfinishedWorkSaved { step_name, changes } => {
            record = keep_step_work(record, step_name, changes);
        }
        RunEvent::LogAppended { line } => {
            record.run.log.push(fit_log_line(line)?);
        }
        RunEvent::SessionStarted {
            session,
            step_name: Some(step_name),
        } => {
            record = keep_own_session(record, step_name, session, runner_id);
            record.run.agent_session = None;
        }
        RunEvent::SessionStarted { session, .. } => {
            record.run.agent_session = Some(session.clone());
        }
        RunEvent::MessagesRead { count, step_name } => {
            if let Some(step_name) = step_name {
                record = keep_heard_messages(record, step_name, *count);
            }
            let reader = step_name.as_deref();
            mark_messages_read(&mut record.run, reader, *count, now);
        }
        RunEvent::WorktreeCreated { branch } => {
            record.run.worktree_branch = Some(branch.clone());
        }
        RunEvent::LinkChanged { link } => {
            change_run(&mut record, |run| {
                Ok(record_link_change(run, *link, now))
            })?;
        }
        RunEvent::StepStatusChanged { .. }
        | RunEvent::SlashCommandsListed { .. }
        | RunEvent::QuestionAsked { .. }
        | RunEvent::Failed { .. }
        | RunEvent::StepResultRecorded { .. }
        | RunEvent::Finished => {
            change_run(&mut record, |run| {
                let changed = change_steps(run, event, runner_id, now)?;
                match reporting.workflow {
                    Some(workflow) => Ok(advance_newly_done_steps(
                        run, &changed, workflow, now,
                    )?),
                    None => Ok(changed),
                }
            })?;
        }
    }
    Ok(record)
}

fn change_run(
    record: &mut RunRecord,
    change: impl FnOnce(&Run) -> Result<Run, ServerError>,
) -> Result<(), ServerError> {
    let log = mem::take(&mut record.run.log);
    let chat = mem::take(&mut record.run.chat);
    record.run = Run {
        log,
        chat,
        ..change(&record.run)?
    };
    Ok(())
}

fn change_steps(
    run: &Run,
    event: &RunEvent,
    runner_id: &DeviceId,
    now: DateTime<Utc>,
) -> Result<Run, RunProblem> {
    match event {
        RunEvent::StepStatusChanged { step_name, status } => {
            apply_step_status(run, step_name, *status, now)
        }
        RunEvent::SlashCommandsListed {
            step_name,
            commands,
        } => Ok(list_slash_commands(run, step_name, commands)),
        RunEvent::QuestionAsked {
            step_name,
            question,
        } => ask_question(run, step_name, question, now),
        RunEvent::Failed { failure } => {
            fail_step(run, failure, runner_id, now)
        }
        RunEvent::StepResultRecorded {
            step_name,
            result,
            outcome,
        } => record_step_result(run, step_name, result, outcome.as_deref()),
        RunEvent::Finished => finish_held_steps(run.clone(), runner_id, now),
        _ => Ok(run.clone()),
    }
}

fn name_held_step(event: &RunEvent) -> Option<&str> {
    match event {
        RunEvent::StepStatusChanged { step_name, .. }
        | RunEvent::UnfinishedWorkSaved { step_name, .. }
        | RunEvent::SlashCommandsListed { step_name, .. }
        | RunEvent::QuestionAsked { step_name, .. }
        | RunEvent::StepResultRecorded { step_name, .. } => Some(step_name),
        RunEvent::Failed { failure } => Some(&failure.step_name),
        RunEvent::SessionStarted { step_name, .. }
        | RunEvent::MessagesRead { step_name, .. } => step_name.as_deref(),
        RunEvent::ChatAppended { .. }
        | RunEvent::LogAppended { .. }
        | RunEvent::WorktreeCreated { .. }
        | RunEvent::LinkChanged { .. }
        | RunEvent::Finished => None,
    }
}

fn refuse_person_message(message: &ChatMessage) -> Result<(), ServerError> {
    if message.author == ChatAuthor::You {
        return Err(ServerError::Forbidden(
            "a runner cannot write as the person",
        ));
    }
    Ok(())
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
) -> Result<Run, RunProblem> {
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
) -> Result<Run, RunProblem> {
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
