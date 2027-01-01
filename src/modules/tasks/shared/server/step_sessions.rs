use agon_shared::ids::DeviceId;

use crate::devices::{RunRecord, StepSession};
use crate::tasks::shared::{ChatAuthor, Run, is_message_for};

pub fn keep_own_session(
    mut record: RunRecord,
    step_name: &str,
    session: &str,
    runner_id: &DeviceId,
) -> RunRecord {
    let own_session = StepSession {
        session: session.to_owned(),
        runner_id: runner_id.clone(),
        heard_user_messages: 0,
    };
    record
        .step_sessions
        .insert(step_name.to_owned(), own_session);
    record
}

pub fn keep_heard_messages(
    mut record: RunRecord,
    step_name: &str,
    heard_user_messages: usize,
) -> RunRecord {
    if let Some(own_session) = record.step_sessions.get_mut(step_name) {
        own_session.heard_user_messages = heard_user_messages;
    }
    record
}

pub fn count_heard_messages(record: &RunRecord, step_name: &str) -> usize {
    match record.step_sessions.get(step_name) {
        Some(own_session) => own_session.heard_user_messages,
        None => count_read_user_messages(&record.run, step_name),
    }
}

fn count_read_user_messages(run: &Run, step_name: &str) -> usize {
    run.chat
        .iter()
        .filter(|message| {
            message.author == ChatAuthor::You
                && message.read_at.is_some()
                && is_message_for(message, step_name, &run.steps)
        })
        .count()
}

pub fn show_own_session(record: &RunRecord, step_name: &str) -> Run {
    let run = &record.run;
    let Some(own_session) = record.step_sessions.get(step_name) else {
        return run.clone();
    };
    let is_on_its_computer = run.steps.iter().any(|step| {
        step.name == step_name
            && step.runner.as_ref() == Some(&own_session.runner_id)
    });
    Run {
        agent_session: is_on_its_computer.then(|| own_session.session.clone()),
        ..run.clone()
    }
}
