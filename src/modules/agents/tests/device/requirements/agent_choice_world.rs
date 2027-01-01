use serde_json::{Value, json};

use crate::support::error_description::describe;
use crate::support::json_text::read_text;
use crate::support::requirements::agent_starts::{
    AgentStart, wait_for_start_under,
};
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::fleet_workflows::start_created_task;
use crate::support::requirements::runner_process::StartingPlace;
use crate::support::simulated_engine::SimulatedEngine;

pub const CONTAINER_PLACE: &str = "container";
pub const OWN_RUNNER_NAME: &str = "office-pc";
const TASK_TITLE: &str = "Chosen agent";
const TASK_AGENT_KEY: &str = "agent-key-1";
const AGENT_KEY_START: &str = "agent-key-";

#[derive(Debug, Default)]
pub struct AgentChoiceWorld {
    fleet: Option<Fleet>,
    pub doer: Option<Value>,
    pub refusal: Option<String>,
    pub expected_state: Option<&'static str>,
    pub last_listed: Option<u64>,
    pub run_id: Option<String>,
    pub left_login: Value,
    pub sandbox_engine: Option<SimulatedEngine>,
    pub agent_key: Option<String>,
    pub last_start: Option<AgentStart>,
    pub earlier_renewal: Option<String>,
    started_agents: u32,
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

    pub fn pair_with_sandbox(
        &mut self,
        runner_name: &str,
        starting_place: StartingPlace,
    ) -> Result<(), String> {
        if self.sandbox_engine.is_some() {
            return Ok(());
        }
        let engine = SimulatedEngine::new().map_err(describe)?;
        let records = self.fleet()?.records_folder().to_path_buf();
        let script = engine.describe_program(Some(&records));
        self.sandbox_engine = Some(engine);
        self.pair_with_engine(runner_name, starting_place, script)
    }

    pub fn pair_with_engine(
        &mut self,
        runner_name: &str,
        starting_place: StartingPlace,
        engine_script: String,
    ) -> Result<(), String> {
        let fleet = self.fleet()?;
        fleet.starting_place = starting_place;
        fleet.engine_script = Some(engine_script);
        fleet.agent_place = CONTAINER_PLACE;
        fleet.pair_runner(runner_name)
    }

    pub fn engine(&self) -> Result<&SimulatedEngine, String> {
        let engine = self.sandbox_engine.as_ref();
        engine.ok_or_else(|| "no sandbox is on".to_owned())
    }

    pub fn planned_doer(&self) -> Result<Value, String> {
        self.doer
            .clone()
            .ok_or_else(|| "no task is planned".to_owned())
    }

    pub fn plan_agent_key(&mut self) -> String {
        self.started_agents += 1;
        let agent_key = format!("{AGENT_KEY_START}{}", self.started_agents);
        self.agent_key = Some(agent_key.clone());
        agent_key
    }

    pub fn create_task(&mut self, doer: &Value) -> Result<String, String> {
        let planned_key = self.agent_key.clone();
        let agent_key = planned_key.unwrap_or(TASK_AGENT_KEY.to_owned());
        let fleet = self.fleet()?;
        let task = fleet.run(&json!({
            "command": "create_task",
            "start": "later",
            "task": {
                "workspace_id": fleet.workspace_id,
                "project_id": fleet.project_id,
                "title": TASK_TITLE,
                "details": agent_key,
                "doer": doer,
                "runs_on": { "kind": "any_free_runner" },
                "agent_place": fleet.agent_place,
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
        let task_id = self.create_task(&doer)?;
        let run_id = start_created_task(self.fleet()?, &task_id)?;
        self.run_id = Some(run_id);
        Ok(())
    }

    pub fn wait_for_agent_start(&mut self) -> Result<AgentStart, String> {
        let fleet = self.fleet()?;
        let runner_data = fleet.runner_data_folder(OWN_RUNNER_NAME)?;
        let records = fleet.records_folder();
        wait_for_start_under(records, TASK_AGENT_KEY, &runner_data)
    }
}
