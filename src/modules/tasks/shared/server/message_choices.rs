use agon_shared::answering::ServerError;

use super::agent_handovers::{check_handover, refuse_other_agent};
use super::run_starts::find_run_workflow;
use crate::agents::{AgentChoice, check_agent_choice, read_step_choice};
use crate::devices::{RunRecord, StoredState};
use crate::tasks::shared::{ChatAuthor, ChatMessage, Task, TaskDoer};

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
