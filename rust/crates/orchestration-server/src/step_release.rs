use orchestration_api::updates::ChangeTopic;
use orchestration_core::run_lifecycle::derive_run_status;

use crate::change::Change;
use crate::run_changes::requeue_step;
use crate::run_starts::{describe_run, sync_task_status};
use crate::run_tokens::withdraw_ended_tokens;
use crate::stored_state::{RunRecord, StoredState};
use crate::withdrawn_requests::withdraw_forsaken_requests;

const EVENT_TEXT_SEPARATOR: &str = "; ";

pub fn release_steps(
    state: &mut StoredState,
    mut record: RunRecord,
    step_names: &[String],
) -> Change<usize> {
    let mut released_steps = Vec::new();
    for step in &record.run.steps {
        if step_names.contains(&step.name) {
            released_steps.push(requeue_step(step));
        } else {
            released_steps.push(step.clone());
        }
    }
    record.run.status = derive_run_status(&released_steps);
    record.run.steps = released_steps;
    withdraw_ended_tokens(&mut record);
    withdraw_forsaken_requests(state, &record);

    let run_label = describe_run(state, &record.run);
    let run_id = record.run.id;
    let task_id = record.run.task_id;
    state.runs.insert(run_id, record);
    sync_task_status(state, task_id);

    let mut event_texts = Vec::new();
    for step_name in step_names {
        event_texts.push(format!(
            "Put step {step_name} of {run_label} back to the queue"
        ));
    }
    let event_text = event_texts.join(EVENT_TEXT_SEPARATOR);
    let topic = ChangeTopic::Run { run_id };
    Change::recorded(step_names.len(), topic, event_text)
}
