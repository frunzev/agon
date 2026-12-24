use orchestration_core::agent_catalog::check_agent_choice;
use orchestration_core::agent_kind_label::describe_agent_kind;
use orchestration_core::run::ChatMessage;
use orchestration_core::task::{Task, TaskDoer};
use orchestration_core::workflow::AgentKind;

use crate::error::ServerError;
use crate::run_starts::find_run_workflow;
use crate::stored_state::{RunRecord, StoredState};

pub fn check_message_choice(
    state: &StoredState,
    record: &RunRecord,
    message: &ChatMessage,
) -> Result<(), ServerError> {
    let Some(choice) = &message.choice else {
        return Ok(());
    };
    check_agent_choice(choice)?;

    let task = state
        .tasks
        .get(&record.run.task_id)
        .ok_or(ServerError::NotFound("the task"))?;
    if !works_on_run(state, record, task, choice.agent) {
        let agent_name = describe_agent_kind(choice.agent);
        return Err(ServerError::Invalid(format!(
            "{agent_name} does not work on this run"
        )));
    }
    Ok(())
}

fn works_on_run(
    state: &StoredState,
    record: &RunRecord,
    task: &Task,
    agent: AgentKind,
) -> bool {
    if let TaskDoer::OneAgent(task_choice) = &task.doer {
        return task_choice.agent == agent;
    }
    find_run_workflow(state, record).is_some_and(|workflow| {
        workflow.agents.iter().any(|step| step.kind == Some(agent))
    })
}
