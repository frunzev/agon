use std::collections::BTreeMap;

use agon_shared::answering::ServerError;
use chrono::{DateTime, Utc};
use orchestration_core::agent_choice::AgentChoice;
use orchestration_core::agent_kind_label::label_agent_kind;
use orchestration_core::agent_subscription::describe_subscription;
use orchestration_core::run::{LogLine, Run, RunStep};
use orchestration_core::run_lifecycle::is_run_finished;
use orchestration_core::task::{Task, TaskDoer, TaskPlace};

use crate::follow_ups::{find_last_agent_step, wake_run};
use crate::run_changes::cancel_run_record;
use crate::stored_state::{RunRecord, StoredState};
use crate::subscription_rules::{
    check_subscription_place, keep_runners_with_subscription,
};

pub fn check_handover(
    state: &StoredState,
    record: &RunRecord,
    task: &Task,
    choice: &AgentChoice,
) -> Result<(), ServerError> {
    let is_project_task = matches!(task.place, TaskPlace::InProject { .. });
    let has_one_agent = matches!(task.doer, TaskDoer::OneAgent(_));
    if !is_project_task || !has_one_agent {
        return Err(refuse_other_agent(choice));
    }
    check_subscription_place(task, choice)?;

    let holder = find_last_agent_step(&record.run.steps)
        .and_then(|step| step.runner.as_ref())
        .and_then(|runner_id| state.runners.get(runner_id));
    let Some(holder) = holder else {
        return Ok(());
    };
    let able_runners = keep_runners_with_subscription(
        std::slice::from_ref(holder),
        choice.extra_subscription(),
    );
    if able_runners.is_empty() {
        let agent_name =
            describe_subscription(choice.agent, choice.subscription);
        return Err(ServerError::Invalid(format!(
            "{agent_name} is not logged in on the computer of this task"
        )));
    }
    Ok(())
}

pub fn refuse_other_agent(choice: &AgentChoice) -> ServerError {
    let agent_name = describe_subscription(choice.agent, choice.subscription);
    ServerError::Invalid(format!("{agent_name} does not work on this run"))
}

pub fn hand_run_over(
    state: &StoredState,
    record: &RunRecord,
    choice: &AgentChoice,
    now: DateTime<Utc>,
) -> Result<RunRecord, ServerError> {
    let ended = if is_run_finished(record.run.status) {
        record.clone()
    } else {
        cancel_run_record(record, now)?
    };
    let woken = wake_run(state, &ended, now)?;
    Ok(introduce_new_agent(woken, label_agent_kind(choice.agent)))
}

fn introduce_new_agent(woken: RunRecord, agent_name: &str) -> RunRecord {
    let mut steps = Vec::new();
    for step in woken.run.steps {
        steps.push(RunStep {
            name: agent_name.to_owned(),
            slash_commands: Vec::new(),
            ..step
        });
    }
    let mut log = Vec::new();
    for line in woken.run.log {
        log.push(LogLine {
            step_name: agent_name.to_owned(),
            ..line
        });
    }
    RunRecord {
        run: Run {
            steps,
            log,
            agent_session: None,
            ..woken.run
        },
        pinned_steps: keep_for_agent(woken.pinned_steps, agent_name),
        unfinished_work: keep_for_agent(woken.unfinished_work, agent_name),
        follow_ups: BTreeMap::new(),
        step_sessions: BTreeMap::new(),
        ..woken
    }
}

fn keep_for_agent<Kept>(
    kept_by_step: BTreeMap<String, Kept>,
    agent_name: &str,
) -> BTreeMap<String, Kept> {
    kept_by_step
        .into_values()
        .map(|kept| (agent_name.to_owned(), kept))
        .collect()
}
