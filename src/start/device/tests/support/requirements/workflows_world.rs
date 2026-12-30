use std::collections::BTreeMap;
use std::sync::Arc;

use agon_shared::clock::SystemClock;
use serde_json::{Value, json};

use crate::support::json_text::read_text;
use crate::support::requirements::fleet::{
    CLIENT_DEVICE_NAME, Fleet, WORKSPACE_NAME,
};
use crate::support::requirements::fleet_work::TASK_DETAILS;
use crate::support::requirements::fleet_workflows::{
    WorkflowAgentPlan, WorkflowPlan, all_workspaces,
    create_task_with_workflow, create_workflow, sign_workflow,
    start_created_task,
};
use crate::support::requirements::runners_world::convert_label_to_step_name;

const AGENT_KEY_PREFIX: &str = "agent-key-";

#[derive(Clone, Debug)]
struct CreatedWorkflow {
    id: String,
    agents: Vec<WorkflowAgentPlan>,
}

#[derive(Clone, Debug)]
pub struct StartedAgent {
    pub run_id: String,
    pub agent: WorkflowAgentPlan,
}

#[derive(Debug, Default)]
pub struct WorkflowsWorld {
    fleet: Option<Fleet>,
    workspace_ids: BTreeMap<String, String>,
    pub requested_steps: BTreeMap<String, Vec<String>>,
    pub creation_refusal: Option<String>,
    pub deletion_refusal: Option<String>,
    pub placed_agents: Vec<WorkflowAgentPlan>,
    pub shown_workflow: Option<Value>,
    pub signing_outcome: Option<Result<Value, String>>,
    workflows: BTreeMap<String, CreatedWorkflow>,
    task_ids: BTreeMap<String, String>,
    runs: BTreeMap<String, String>,
    next_agent_number: u32,
}

impl WorkflowsWorld {
    pub fn fleet(&mut self) -> Result<&mut Fleet, String> {
        if self.fleet.is_none() {
            self.start_fleet_in(WORKSPACE_NAME)?;
        }
        self.fleet
            .as_mut()
            .ok_or_else(|| "the fleet is missing".into())
    }

    pub fn start_fleet_in(
        &mut self,
        workspace_name: &str,
    ) -> Result<(), String> {
        if self.fleet.is_some() {
            return Err("the user already has a workspace".into());
        }
        let fleet = Fleet::start_with(
            CLIENT_DEVICE_NAME,
            workspace_name,
            Arc::new(SystemClock),
        )?;
        let workspace_id = fleet.workspace_id.clone();
        self.workspace_ids
            .insert(workspace_name.to_owned(), workspace_id);
        self.fleet = Some(fleet);
        Ok(())
    }

    pub fn add_workspace(&mut self, name: &str) -> Result<(), String> {
        let created = self.fleet()?.run(&json!({
            "command": "create_workspace",
            "name": name,
        }))?;
        let workspace_id = read_text(&created, "/id")?;
        self.workspace_ids.insert(name.to_owned(), workspace_id);
        Ok(())
    }

    pub fn workspace_id(&mut self, name: &str) -> Result<String, String> {
        self.fleet()?;
        let workspace_id = self.workspace_ids.get(name).cloned();
        workspace_id.ok_or_else(|| format!("the user has no workspace {name}"))
    }

    pub fn plan_agent(
        &mut self,
        label: &str,
        kind: &str,
        runs_on: Value,
    ) -> WorkflowAgentPlan {
        self.next_agent_number += 1;
        WorkflowAgentPlan {
            name: convert_label_to_step_name(label),
            agent_key: format!("{AGENT_KEY_PREFIX}{}", self.next_agent_number),
            kind: kind.to_owned(),
            runs_on,
            limits: json!({}),
        }
    }

    pub fn create_signed_workflow(
        &mut self,
        label: &str,
        agents: Vec<WorkflowAgentPlan>,
        connections: Vec<Value>,
    ) -> Result<(), String> {
        let fleet = self.fleet()?;
        let name = convert_label_to_step_name(label);
        let plan = WorkflowPlan {
            workspace_id: &fleet.workspace_id,
            name: &name,
            availability: all_workspaces(),
            agents: &agents,
            connections,
        };
        let id = create_workflow(fleet, &plan)?;
        sign_workflow(fleet, &id)?;
        let created = CreatedWorkflow { id, agents };
        self.workflows.insert(label.to_owned(), created);
        Ok(())
    }

    pub fn remember_workflow(&mut self, label: &str, id: String) {
        let agents = Vec::new();
        self.workflows
            .insert(label.to_owned(), CreatedWorkflow { id, agents });
    }

    fn workflow_id(&self, label: &str) -> Result<String, String> {
        let workflow = self.workflows.get(label);
        workflow
            .map(|workflow| workflow.id.clone())
            .ok_or_else(|| format!("the workflow {label} was never made"))
    }

    pub fn sign_again(&mut self, label: &str) -> Result<(), String> {
        let workflow_id = self.workflow_id(label)?;
        sign_workflow(self.fleet()?, &workflow_id)
    }

    pub fn save_task(&mut self, label: &str) -> Result<String, String> {
        if let Some(task_id) = self.task_ids.get(label) {
            return Ok(task_id.clone());
        }
        let workflow_id = self.workflow_id(label)?;
        let fleet = self.fleet()?;
        let task_id = create_task_with_workflow(
            fleet,
            label,
            TASK_DETAILS,
            &workflow_id,
        )?;
        self.task_ids.insert(label.to_owned(), task_id.clone());
        Ok(task_id)
    }

    pub fn start_run(&mut self, label: &str) -> Result<String, String> {
        if let Some(run_id) = self.runs.get(label) {
            return Ok(run_id.clone());
        }
        let task_id = self.save_task(label)?;
        let run_id = start_created_task(self.fleet()?, &task_id)?;
        self.runs.insert(label.to_owned(), run_id.clone());
        Ok(run_id)
    }

    pub fn start_run_of_agent(
        &mut self,
        agent_label: &str,
    ) -> Result<StartedAgent, String> {
        let agent_name = convert_label_to_step_name(agent_label);
        let mut workflow_label = None;
        for (label, workflow) in &self.workflows {
            if workflow.agents.iter().any(|agent| agent.name == agent_name) {
                workflow_label = Some(label.clone());
            }
        }
        let workflow_label = workflow_label.ok_or_else(|| {
            format!("no workflow has the agent {agent_label}")
        })?;
        self.start_run(&workflow_label)?;
        self.find_started_agent(agent_label)
    }

    pub fn find_started_agent(
        &self,
        agent_label: &str,
    ) -> Result<StartedAgent, String> {
        let agent_name = convert_label_to_step_name(agent_label);
        for (label, run_id) in &self.runs {
            let Some(workflow) = self.workflows.get(label) else {
                continue;
            };
            let found = workflow
                .agents
                .iter()
                .find(|agent| agent.name == agent_name);
            if let Some(agent) = found {
                return Ok(StartedAgent {
                    run_id: run_id.clone(),
                    agent: agent.clone(),
                });
            }
        }
        Err(format!("no started workflow has the agent {agent_label}"))
    }
}
