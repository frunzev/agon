use serde_json::{Value, json};

use crate::agent_starts::{AgentStart, wait_for_start_under};
use crate::fleet::Fleet;
use crate::fleet_text::read_text;
use crate::fleet_workflows::start_created_task;

pub const OWN_RUNNER_NAME: &str = "office-pc";
const TASK_TITLE: &str = "Chosen agent";
const TASK_AGENT_KEY: &str = "agent-key-1";

#[derive(Debug, Default)]
pub struct AgentChoiceWorld {
    fleet: Option<Fleet>,
    pub doer: Option<Value>,
    pub refusal: Option<String>,
    pub expected_state: Option<&'static str>,
    pub last_listed: Option<u64>,
}

impl AgentChoiceWorld {
    pub fn fleet(&mut self) -> Result<&mut Fleet, String> {
        if self.fleet.is_none() {
            self.fleet = Some(Fleet::start()?);
        }
        self.fleet
            .as_mut()
            .ok_or_else(|| "the fleet is missing".into())
    }

    pub fn planned_doer(&self) -> Result<Value, String> {
        self.doer
            .clone()
            .ok_or_else(|| "no task is planned".to_owned())
    }

    pub fn create_task(&mut self, doer: &Value) -> Result<String, String> {
        let fleet = self.fleet()?;
        let task = fleet.run(&json!({
            "command": "create_task",
            "start": "later",
            "task": {
                "workspace_id": fleet.workspace_id,
                "project_id": fleet.project_id,
                "title": TASK_TITLE,
                "details": TASK_AGENT_KEY,
                "doer": doer,
                "runs_on": { "kind": "any_free_runner" },
                "agent_place": "local_process",
                "skills": [],
                "uses_automatic_skills": false,
                "approval_policy": "never_ask",
            },
        }))?;
        read_text(&task, "/id")
    }

    pub fn start_planned_task(&mut self) -> Result<(), String> {
        self.fleet()?.pair_runner(OWN_RUNNER_NAME)?;
        self.start_task_on_paired_runner()
    }

    pub fn start_task_on_paired_runner(&mut self) -> Result<(), String> {
        let doer = self.planned_doer()?;
        let fleet = self.fleet()?;
        fleet.run(&json!({
            "command": "set_protected_files",
            "workspace_id": fleet.workspace_id,
            "patterns": [],
        }))?;
        let task_id = self.create_task(&doer)?;
        start_created_task(self.fleet()?, &task_id)?;
        Ok(())
    }

    pub fn wait_for_agent_start(&mut self) -> Result<AgentStart, String> {
        let fleet = self.fleet()?;
        let runner_data = fleet.runner_data_folder(OWN_RUNNER_NAME)?;
        let records = fleet.records_folder();
        wait_for_start_under(records, TASK_AGENT_KEY, &runner_data)
    }
}
