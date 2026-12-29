use agon_shared::answering::ServerError;
use orchestration_core::agent_catalog::check_agent_choice;
use orchestration_core::agent_choice::{AgentChoice, read_step_choice};
use orchestration_core::run::{ChatAuthor, ChatMessage};
use orchestration_core::task::{Task, TaskDoer};

use crate::agent_handovers::{check_handover, refuse_other_agent};
use crate::run_starts::find_run_workflow;
use crate::stored_state::{RunRecord, StoredState};

pub fn find_new_agent<'message>(
    state: &StoredState,
    record: &RunRecord,
    message: &'message ChatMessage,
) -> Result<Option<&'message AgentChoice>, ServerError> {
    let Some(choice) = &message.choice else {
        return Ok(None);
    };
    check_agent_choice(choice)?;

    let task = state
        .tasks
        .get(&record.run.task_id)
        .ok_or(ServerError::NotFound("the task"))?;
    if works_on_run(state, record, task, choice) {
        return Ok(None);
    }
    if message.author != ChatAuthor::You {
        return Err(refuse_other_agent(choice));
    }
    check_handover(state, record, task, choice)?;
    Ok(Some(choice))
}

fn works_on_run(
    state: &StoredState,
    record: &RunRecord,
    task: &Task,
    choice: &AgentChoice,
) -> bool {
    if let TaskDoer::OneAgent(task_choice) = &task.doer {
        return task_choice.has_same_subscription(choice);
    }
    find_run_workflow(state, record).is_some_and(|workflow| {
        let mut step_choices =
            workflow.agents.iter().filter_map(read_step_choice);
        step_choices
            .any(|step_choice| step_choice.has_same_subscription(choice))
    })
}
