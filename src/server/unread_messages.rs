use orchestration_core::run::{
    ChatAuthor, ChatMessage, Run, RunStatus, RunStep,
};
use orchestration_core::run_lifecycle::is_run_finished;

use crate::follow_ups::{find_last_agent_step, queue_follow_up};
use crate::step_sessions::count_heard_messages;
use crate::stored_state::RunRecord;

pub fn go_on_with_unread_messages(
    earlier_run: &Run,
    record: RunRecord,
) -> RunRecord {
    let step_to_go_on = find_step_to_go_on(earlier_run, &record);
    let queued = step_to_go_on.map(|step| queue_follow_up(&record, step));
    queued.unwrap_or(record)
}

fn find_step_to_go_on<'record>(
    earlier_run: &Run,
    record: &'record RunRecord,
) -> Option<&'record RunStep> {
    let run = &record.run;
    let has_just_ended_well =
        !is_run_finished(earlier_run.status) && run.status == RunStatus::Done;
    if !has_just_ended_well || !has_unread_user_message(&run.chat) {
        return None;
    }

    let last_step = find_last_agent_step(&run.steps)?;
    let latest_follow_up = record.follow_ups.get(&last_step.name);
    let heard_count = count_heard_messages(record, &last_step.name);
    let has_read_nothing_since = latest_follow_up.is_some_and(|follow_up| {
        follow_up.answered_user_messages == heard_count
    });
    (!has_read_nothing_since).then_some(last_step)
}

fn has_unread_user_message(chat: &[ChatMessage]) -> bool {
    chat.iter().any(|message| {
        message.author == ChatAuthor::You && message.read_at.is_none()
    })
}
