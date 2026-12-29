use orchestration_core::device::{Runner, RunnerTarget};
use orchestration_core::run::RunStep;
use orchestration_core::task::Task;
use orchestration_core::workflow::{Workflow, WorkflowAgent};

use crate::stored_state::RunRecord;

pub fn leave_lost_runner(
    record: &RunRecord,
    step: &RunStep,
    target: RunnerTarget,
    runners: &[Runner],
) -> RunnerTarget {
    let RunnerTarget::SpecificRunner { device_id } = &target else {
        return target;
    };
    let is_online = runners
        .iter()
        .any(|runner| runner.online && runner.device_id == *device_id);
    let is_lost = record.lost_runners.contains(device_id)
        && !record.pinned_steps.contains_key(&step.name);
    if is_lost && !is_online {
        return RunnerTarget::AnyFreeRunner;
    }
    target
}

pub fn target_for_step(
    record: &RunRecord,
    step: &RunStep,
    task: &Task,
    workflow: Option<&Workflow>,
) -> RunnerTarget {
    if let Some(pinned_runner) = record.pinned_steps.get(&step.name) {
        return RunnerTarget::SpecificRunner {
            device_id: pinned_runner.clone(),
        };
    }
    let agent = workflow.and_then(|workflow| find_agent(workflow, step));
    agent.map_or_else(|| task.runs_on.clone(), |agent| agent.runs_on.clone())
}

pub fn find_agent<'workflow>(
    workflow: &'workflow Workflow,
    step: &RunStep,
) -> Option<&'workflow WorkflowAgent> {
    workflow
        .agents
        .iter()
        .find(|agent| Some(agent.id) == step.agent_id)
}
