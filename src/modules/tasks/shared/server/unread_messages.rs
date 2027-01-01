use super::follow_ups::{find_reading_step, queue_follow_up};
use super::step_sessions::count_heard_messages;
use crate::devices::RunRecord;
use crate::tasks::shared::{
    ChatAuthor, Run, RunStatus, RunStep, is_run_finished,
};

pub fn go_on_with_unread_messages(
    earlier_run: &Run,
    record: RunRecord,
) -> RunRecord {
    let run = &record.run;
    let has_just_ended_well =
        !is_run_finished(earlier_run.status) && run.status == RunStatus::Done;
    if !has_just_ended_well {
        return record;
    }

    let mut queued = record.clone();
    for step in list_steps_to_go_on(&record) {
        queued = queue_follow_up(&queued, step);
    }
    queued
}

fn list_steps_to_go_on(record: &RunRecord) -> Vec<&RunStep> {
    let run = &record.run;
    let mut steps_to_go_on: Vec<&RunStep> = Vec::new();
    for message in &run.chat {
        if message.author != ChatAuthor::You || message.read_at.is_some() {
            continue;
        }
        let Some(reader) =
            find_reading_step(&run.steps, message.for_step.as_deref())
        else {
            continue;
        };
        let is_listed =
            steps_to_go_on.iter().any(|step| step.name == reader.name);
        if !is_listed && !has_read_nothing_since(record, reader) {
            steps_to_go_on.push(reader);
        }
    }
    steps_to_go_on
}

fn has_read_nothing_since(record: &RunRecord, step: &RunStep) -> bool {
    let heard_count = count_heard_messages(record, &step.name);
    let latest_follow_up = record.follow_ups.get(&step.name);
    latest_follow_up.is_some_and(|follow_up| {
        follow_up.answered_user_messages == heard_count
    })
}
