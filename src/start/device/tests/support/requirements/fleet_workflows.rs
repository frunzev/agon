use serde_json::{Value, json};

use crate::support::json_text::read_text;
use crate::support::requirements::fleet::Fleet;
use crate::support::shown_workflows::sign_as_shown;

const AGENT_ID_PREFIX: &str = "00000000-0000-0000-0000-";
const AGENT_ID_NUMBER_WIDTH: usize = 12;

#[derive(Clone, Debug)]
pub struct WorkflowAgentPlan {
    pub name: String,
    pub agent_key: String,
    pub kind: String,
    pub runs_on: Value,
    pub limits: Value,
}

#[derive(Clone, Debug)]
pub struct WorkflowPlan<'plan> {
    pub workspace_id: &'plan str,
    pub name: &'plan str,
    pub availability: Value,
    pub agents: &'plan [WorkflowAgentPlan],
    pub connections: Vec<Value>,
}

pub fn agent_id_for(agent_key: &str) -> String {
    let number: String =
        agent_key.chars().filter(char::is_ascii_digit).collect();
    format!("{AGENT_ID_PREFIX}{number:0>AGENT_ID_NUMBER_WIDTH$}")
}

pub fn all_workspaces() -> Value {
    json!({ "kind": "all_workspaces" })
}

pub fn only_workspace(workspace_id: &str) -> Value {
    json!({ "kind": "only_workspaces", "workspaces": [workspace_id] })
}

pub fn connect_agents(
    from: &WorkflowAgentPlan,
    to: &WorkflowAgentPlan,
) -> Value {
    json!({
        "from": agent_id_for(&from.agent_key),
        "to": agent_id_for(&to.agent_key),
    })
}

pub fn connect_in_order(agents: &[WorkflowAgentPlan]) -> Vec<Value> {
    let mut connections = Vec::new();
    for pair in agents.windows(2) {
        connections.push(connect_agents(&pair[0], &pair[1]));
    }
    connections
}

pub fn describe_agent(
    position: usize,
    agent: &WorkflowAgentPlan,
    approval_policy: &str,
) -> Value {
    json!({
        "id": agent_id_for(&agent.agent_key),
        "name": agent.name,
        "kind": agent.kind,
        "task": agent.agent_key,
        "runs_on": agent.runs_on,
        "skills": [],
        "uses_automatic_skills": false,
        "approval_policy": approval_policy,
        "limits": agent.limits,
        "position": { "horizontal": position, "vertical": 0.0 },
    })
}

pub fn create_workflow(
    fleet: &Fleet,
    plan: &WorkflowPlan<'_>,
) -> Result<String, String> {
    let mut agents = Vec::new();
    for (position, agent) in plan.agents.iter().enumerate() {
        let approval_policy = fleet.approval_policy;
        agents.push(describe_agent(position, agent, approval_policy));
    }
    let workflow = fleet.run(&json!({
        "command": "create_workflow",
        "workspace_id": plan.workspace_id,
        "name": plan.name,
        "availability": plan.availability,
        "agents": agents,
        "connections": plan.connections,
    }))?;
    read_text(&workflow, "/workflow/id")
}

pub fn sign_workflow(fleet: &Fleet, workflow_id: &str) -> Result<(), String> {
    sign_as_shown(|command| fleet.run(command), &json!(workflow_id))?;
    Ok(())
}

pub fn describe_task_with_workflow(
    fleet: &Fleet,
    title: &str,
    details: &str,
    workflow_id: &str,
) -> Value {
    let doer = json!({ "kind": "workflow", "workflow_id": workflow_id });
    describe_task(fleet, title, details, &doer)
}

pub fn describe_task(
    fleet: &Fleet,
    title: &str,
    details: &str,
    doer: &Value,
) -> Value {
    json!({
        "workspace_id": fleet.workspace_id,
        "project_id": fleet.project_id,
        "title": title,
        "details": details,
        "doer": doer,
        "runs_on": { "kind": "any_free_runner" },
        "agent_place": fleet.agent_place,
        "skills": [],
        "uses_automatic_skills": false,
        "approval_policy": "never_ask",
    })
}

pub fn create_described_task(
    fleet: &Fleet,
    task: &Value,
) -> Result<String, String> {
    let created = fleet.run(&json!({
        "command": "create_task",
        "start": "later",
        "task": task,
    }))?;
    read_text(&created, "/id")
}

pub fn create_task_with_workflow(
    fleet: &Fleet,
    title: &str,
    details: &str,
    workflow_id: &str,
) -> Result<String, String> {
    let task = describe_task_with_workflow(fleet, title, details, workflow_id);
    create_described_task(fleet, &task)
}

pub fn start_created_task(
    fleet: &Fleet,
    task_id: &str,
) -> Result<String, String> {
    let run = fleet.run(&json!({
        "command": "start_task",
        "task_id": task_id,
    }))?;
    read_text(&run, "/id")
}

fn list_workflow_views(
    fleet: &Fleet,
    workspace_id: &str,
) -> Result<Vec<Value>, String> {
    let listed = fleet.run(&json!({
        "command": "list_workflows",
        "workspace_id": workspace_id,
    }))?;
    let views = listed.as_array().ok_or("the workflow list is no list")?;
    Ok(views.clone())
}

pub fn list_workflow_names(
    fleet: &Fleet,
    workspace_id: &str,
) -> Result<Vec<String>, String> {
    let mut names = Vec::new();
    for view in list_workflow_views(fleet, workspace_id)? {
        names.push(read_text(&view, "/workflow/name")?);
    }
    Ok(names)
}

pub fn find_saved_workflow(
    fleet: &Fleet,
    workspace_id: &str,
    workflow_name: &str,
) -> Result<Value, String> {
    let views = list_workflow_views(fleet, workspace_id)?;
    let view = views
        .into_iter()
        .find(|view| view["workflow"]["name"] == workflow_name);
    view.ok_or_else(|| format!("no workflow {workflow_name} is saved"))
}

pub fn read_saved_step_names(
    fleet: &Fleet,
    workspace_id: &str,
    workflow_name: &str,
) -> Result<Vec<String>, String> {
    let view = find_saved_workflow(fleet, workspace_id, workflow_name)?;
    let shown_names = view["agent_names"].as_array().cloned();
    let mut step_names = Vec::new();
    for shown_name in shown_names.unwrap_or_default() {
        let step_name = shown_name.as_str().ok_or("a step has no name")?;
        step_names.push(step_name.to_owned());
    }
    Ok(step_names)
}

fn name_saved_agent(workflow: &Value, agent_id: &Value) -> Option<String> {
    let agents = workflow["agents"].as_array()?;
    let agent = agents.iter().find(|agent| &agent["id"] == agent_id)?;
    agent["name"].as_str().map(str::to_owned)
}

pub fn read_saved_step_links(
    fleet: &Fleet,
    workspace_id: &str,
    workflow_name: &str,
) -> Result<Vec<(String, String)>, String> {
    let view = find_saved_workflow(fleet, workspace_id, workflow_name)?;
    let workflow = &view["workflow"];
    let connections = workflow["connections"].as_array().cloned();
    let mut links = Vec::new();
    for connection in connections.unwrap_or_default() {
        let from = name_saved_agent(workflow, &connection["from"]);
        let to = name_saved_agent(workflow, &connection["to"]);
        let (Some(from), Some(to)) = (from, to) else {
            return Err(format!("the link {connection} names no step"));
        };
        links.push((from, to));
    }
    Ok(links)
}

pub fn save_workflow(
    fleet: &Fleet,
    workspace_id: &str,
    workflow: &Value,
) -> Result<(), String> {
    fleet.run(&json!({
        "command": "save_workflow",
        "workspace_id": workspace_id,
        "workflow": workflow,
    }))?;
    Ok(())
}
