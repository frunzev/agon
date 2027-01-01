use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{Value, json};

use crate::support::error_description::describe;
use crate::support::git_origin::LOCAL_REPOSITORY_ADDRESS;
use crate::support::json_text::read_text;
use crate::support::requirements::agent_starts::wait_for_start_under;
use crate::support::requirements::conversing_agent::{
    install_conversing_agent, order_agent, read_heard,
};
use crate::support::requirements::fleet::{
    CLIENT_DEVICE_NAME, Fleet, WORKSPACE_NAME,
};
use crate::support::requirements::fleet_on_demand::FleetOnDemand;
use crate::support::requirements::fleet_work::{
    CLAIM_LIMIT, CLAUDE_CODE_KIND, show_run, wait_for_step_running_on,
};
use crate::support::requirements::fleet_workflows::start_created_task;
use crate::support::requirements::shifted_clock::ShiftedClock;
use crate::support::waiting::wait_for;

const AGENT_KEY_PREFIX: &str = "agent-key-";
const RUNNER_PREFIX: &str = "desk-";
pub const PROJECT_NAME: &str = "api";
pub const ASKING_POLICY: &str = "ask_before_risky_actions";
pub const RUNNER_ROLE: &str = "runner";

#[derive(Clone, Debug)]
pub struct SavedTask {
    pub task_id: String,
    pub agent_key: String,
}

#[derive(Clone, Debug)]
pub struct StartedAgent {
    pub run_id: String,
    pub key: String,
    pub runner_name: String,
    pub folder: PathBuf,
}

#[derive(Debug, Default)]
pub struct TaskAgents {
    fleet: FleetOnDemand,
    pub client_name: Option<String>,
    pub agent_kind: Option<String>,
    pub clock: Arc<ShiftedClock>,
    has_project: bool,
    saved_tasks: BTreeMap<String, SavedTask>,
    run_ids: BTreeMap<String, String>,
    started_agents: BTreeMap<String, StartedAgent>,
}

pub fn describe_project(fleet: &Fleet, address: &str) -> Value {
    json!({
        "command": "create_project",
        "workspace_id": fleet.workspace_id,
        "name": PROJECT_NAME,
        "repositories": [{
            "address": address,
            "default_branch": "main",
            "agent_access": "push_after_approval",
        }],
    })
}

pub fn find_repository_folder(folder: &Path) -> Result<String, String> {
    for entry in fs::read_dir(folder).map_err(describe)? {
        let path = entry.map_err(describe)?.path();
        if path.join(".git").exists() {
            let name = path.file_name().unwrap_or_default();
            return Ok(name.to_string_lossy().into_owned());
        }
    }
    Err("the agent has no repository".to_owned())
}

impl TaskAgents {
    pub fn fleet(&mut self) -> Result<&mut Fleet, String> {
        let client_name =
            self.client_name.as_deref().unwrap_or(CLIENT_DEVICE_NAME);
        self.fleet.get_or_start(|| {
            Fleet::start_with(client_name, WORKSPACE_NAME, self.clock.clone())
        })
    }

    pub fn pair_ready_runner(
        &mut self,
        name: &str,
        role: &str,
    ) -> Result<(), String> {
        let fleet = self.fleet()?;
        let pending = fleet.start_joining(name, role)?;
        install_conversing_agent(pending.folders.home.path())?;
        let workspace_id = fleet.workspace_id.clone();
        fleet.approve_join(pending, &workspace_id)
    }

    pub fn use_repository(&mut self, address: &str) -> Result<(), String> {
        let fleet = self.fleet()?;
        let project = fleet.run(&describe_project(fleet, address))?;
        self.adopt_project(&project)
    }

    pub fn adopt_project(&mut self, project: &Value) -> Result<(), String> {
        self.fleet()?.project_id = read_text(project, "/id")?;
        self.has_project = true;
        Ok(())
    }

    pub fn save_task(
        &mut self,
        title: &str,
        approval_policy: &Value,
    ) -> Result<(), String> {
        let agent_kind = self.agent_kind.clone();
        let agent_kind =
            agent_kind.unwrap_or_else(|| CLAUDE_CODE_KIND.to_owned());
        let doer = json!({ "kind": "one_agent", "agent": agent_kind });
        self.save_task_done_by(title, approval_policy, &doer)
    }

    pub fn next_agent_key(&self) -> String {
        let agent_number = self.saved_tasks.len() + 1;
        format!("{AGENT_KEY_PREFIX}{agent_number}")
    }

    pub fn save_task_done_by(
        &mut self,
        title: &str,
        approval_policy: &Value,
        doer: &Value,
    ) -> Result<(), String> {
        if !self.has_project {
            self.use_repository(LOCAL_REPOSITORY_ADDRESS)?;
        }
        let agent_key = self.next_agent_key();
        let fleet = self.fleet()?;
        let task = fleet.run(&json!({
            "command": "create_task",
            "start": "later",
            "task": {
                "workspace_id": fleet.workspace_id,
                "project_id": fleet.project_id,
                "title": title,
                "details": agent_key,
                "doer": doer,
                "runs_on": { "kind": "any_free_runner" },
                "agent_place": "local_process",
                "skills": [],
                "uses_automatic_skills": true,
                "approval_policy": approval_policy,
            },
        }))?;
        let saved_task = SavedTask {
            task_id: read_text(&task, "/id")?,
            agent_key,
        };
        self.saved_tasks.insert(title.to_owned(), saved_task);
        Ok(())
    }

    fn saved_task(&self, title: &str) -> Result<SavedTask, String> {
        let saved_task = self.saved_tasks.get(title).cloned();
        saved_task.ok_or_else(|| format!("no task is named {title}"))
    }

    pub fn queue_run(&mut self, title: &str) -> Result<(), String> {
        let task_id = self.saved_task(title)?.task_id;
        let run_id = start_created_task(self.fleet()?, &task_id)?;
        self.run_ids.insert(title.to_owned(), run_id);
        Ok(())
    }

    pub fn run_id(&self, title: &str) -> Result<String, String> {
        let run_id = self.run_ids.get(title).cloned();
        run_id.ok_or_else(|| format!("no run of {title} was started"))
    }

    pub fn start_agent(&mut self, title: &str) -> Result<(), String> {
        let runner_number = self.started_agents.len() + 1;
        let runner_name = format!("{RUNNER_PREFIX}{runner_number}");
        self.pair_ready_runner(&runner_name, RUNNER_ROLE)?;
        self.start_agent_on(title, &runner_name)
    }

    pub fn start_agent_on(
        &mut self,
        title: &str,
        runner_name: &str,
    ) -> Result<(), String> {
        if !self.run_ids.contains_key(title) {
            self.queue_run(title)?;
        }
        let run_id = self.run_id(title)?;
        let key = self.saved_task(title)?.agent_key;
        let fleet = self.fleet()?;
        let device_id = fleet.runner(runner_name)?.device_id.clone();
        let run = show_run(fleet, &run_id)?;
        let step_name = read_text(&run, "/steps/0/name")?;
        wait_for_step_running_on(fleet, &run_id, &step_name, &device_id)?;

        let runner_data = fleet.runner_data_folder(runner_name)?;
        let records = fleet.records_folder();
        let start = wait_for_start_under(records, &key, &runner_data)
            .map_err(|problem| describe_stuck_run(fleet, &run_id, &problem))?;
        let started_agent = StartedAgent {
            run_id,
            key,
            runner_name: runner_name.to_owned(),
            folder: start.folder,
        };
        self.started_agents.insert(title.to_owned(), started_agent);
        Ok(())
    }

    pub fn agent(&self, title: &str) -> Result<StartedAgent, String> {
        let agent = self.started_agents.get(title).cloned();
        agent.ok_or_else(|| format!("no agent works on {title}"))
    }

    pub fn order(&mut self, title: &str, order: &Value) -> Result<(), String> {
        let key = self.agent(title)?.key;
        order_agent(self.fleet()?.records_folder(), &key, order)
    }

    pub fn read_heard(&mut self, title: &str) -> Result<Vec<Value>, String> {
        let key = self.agent(title)?.key;
        read_heard(self.fleet()?, &key)
    }

    pub fn wait_until_heard(
        &mut self,
        title: &str,
        expected: &Value,
    ) -> Result<(), String> {
        let description = format!("the agent of {title} to hear {expected}");
        wait_for(CLAIM_LIMIT, &description, || {
            let heard = self.read_heard(title)?;
            Ok(heard.contains(expected).then_some(()))
        })
    }
}

fn describe_stuck_run(fleet: &Fleet, run_id: &str, problem: &str) -> String {
    let run = show_run(fleet, run_id);
    format!("{problem}, while the run shows {run:?}")
}
