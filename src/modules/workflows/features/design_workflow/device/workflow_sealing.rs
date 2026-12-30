use std::collections::BTreeMap;

use agon_shared::encryption::{
    WorkspaceKey, WorkspaceKeyChain, seal_shared_text,
};

use crate::devices::NodeError;
use crate::workflows::shared::{
    Workflow, WorkflowAgent, read_step_sealed_texts, render_yaml_scalar,
};
use crate::workspaces::list_current_keys;

pub fn seal_workflow(
    workspace_keys: &[&WorkspaceKey],
    workflow: &Workflow,
) -> Result<Workflow, NodeError> {
    let mut sealed_agents = Vec::new();
    for agent in &workflow.agents {
        sealed_agents.push(WorkflowAgent {
            task: seal_shared_text(workspace_keys, &agent.task)?,
            ..agent.clone()
        });
    }
    Ok(Workflow {
        agents: sealed_agents,
        ..workflow.clone()
    })
}

pub fn reseal_workflow(
    chains: &[&WorkspaceKeyChain],
    workflow: &Workflow,
    stored_workflow: &Workflow,
) -> Result<Workflow, NodeError> {
    let signed_tasks = read_signed_step_tasks(stored_workflow);
    let mut sealed_agents = Vec::new();
    for agent in &workflow.agents {
        let kept_tasks = KeptStepTasks {
            signed: signed_tasks.get(&render_yaml_scalar(&agent.name)),
            stored: find_stored_task(stored_workflow, agent),
        };
        let task = reseal_step_task(chains, agent, &kept_tasks)?;
        sealed_agents.push(WorkflowAgent {
            task,
            ..agent.clone()
        });
    }
    Ok(Workflow {
        agents: sealed_agents,
        ..workflow.clone()
    })
}

struct KeptStepTasks<'kept> {
    signed: Option<&'kept String>,
    stored: Option<&'kept String>,
}

fn read_signed_step_tasks(
    stored_workflow: &Workflow,
) -> BTreeMap<String, String> {
    match &stored_workflow.signature {
        Some(signature) => read_step_sealed_texts(&signature.signed_document),
        None => BTreeMap::new(),
    }
}

fn find_stored_task<'stored>(
    stored_workflow: &'stored Workflow,
    agent: &WorkflowAgent,
) -> Option<&'stored String> {
    let stored_agent = stored_workflow
        .agents
        .iter()
        .find(|stored_agent| stored_agent.id == agent.id);
    stored_agent.map(|stored_agent| &stored_agent.task)
}

fn reseal_step_task(
    chains: &[&WorkspaceKeyChain],
    agent: &WorkflowAgent,
    kept_tasks: &KeptStepTasks<'_>,
) -> Result<String, NodeError> {
    for kept_task in [kept_tasks.signed, kept_tasks.stored] {
        if let Some(kept_task) = kept_task
            && seals_same_text(chains, kept_task, &agent.task)
        {
            return Ok(kept_task.clone());
        }
    }
    Ok(seal_shared_text(&list_current_keys(chains), &agent.task)?)
}

#[must_use]
pub fn seals_same_text(
    chains: &[&WorkspaceKeyChain],
    sealed_text: &str,
    plain_text: &str,
) -> bool {
    chains.iter().all(|chain| {
        chain
            .open_text(sealed_text)
            .is_ok_and(|opened_text| opened_text == plain_text)
    })
}
