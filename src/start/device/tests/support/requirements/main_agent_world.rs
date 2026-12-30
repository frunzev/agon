use std::collections::BTreeMap;
use std::sync::Arc;

use agon_shared::clock::SystemClock;
use serde_json::{Value, json};

use crate::support::json_text::read_text;
use crate::support::requirements::agon_items::{
    create_command, describe_task, find_item, list_command,
};
use crate::support::requirements::agon_talk::AgonTalk;
use crate::support::requirements::agon_workspaces::{WorkPlace, create_place};
use crate::support::requirements::fleet::{CLIENT_DEVICE_NAME, Fleet};
use crate::support::requirements::fleet_on_demand::FleetOnDemand;
use crate::support::requirements::fleet_pairing::RUNNER_ROLE;
use crate::support::requirements::fleet_work::{CLAIM_LIMIT, show_run};
use crate::support::requirements::main_agent_workspace_steps::OutsideWork;
use crate::support::waiting::wait_for;

const USER_WORKSPACE_NAME: &str = "home";
const PROJECT_NAME: &str = "app";
const AGENT_KEY_PREFIX: &str = "agent-key-";
const TASK_RUNNER_PREFIX: &str = "task-runner-";

#[derive(Clone, Debug)]
pub struct NamedItem {
    pub kind: String,
    pub label: String,
}

#[derive(Clone, Debug)]
pub struct TaskAgent {
    pub run_id: String,
    pub key: String,
}

#[derive(Debug, Default)]
pub struct MainAgentWorld {
    fleet: FleetOnDemand,
    pub talk: AgonTalk,
    places: BTreeMap<String, WorkPlace>,
    pub task_agents: BTreeMap<String, TaskAgent>,
    pub outside_work: Option<OutsideWork>,
    pub outside_results: Vec<Value>,
    pub known_item: Option<NamedItem>,
    pub open_page: Option<Value>,
    pub expected_change: Option<(String, Value)>,
    pub read_answer: Option<String>,
    pub app_commands: Vec<Value>,
    pub agon_chat: Option<Value>,
    pub opened_chat: Option<Value>,
}

fn start_user_fleet() -> Result<Fleet, String> {
    Fleet::start_with(
        CLIENT_DEVICE_NAME,
        USER_WORKSPACE_NAME,
        Arc::new(SystemClock),
    )
}

fn find_home(fleet: &Fleet) -> WorkPlace {
    WorkPlace {
        workspace_id: fleet.workspace_id.clone(),
        project_id: fleet.project_id.clone(),
    }
}

impl MainAgentWorld {
    pub fn fleet(&mut self) -> Result<&mut Fleet, String> {
        self.fleet.get_or_start(start_user_fleet)
    }

    pub fn hear_words(
        &mut self,
        message: &str,
        words: &str,
    ) -> Result<(), String> {
        let fleet = self.fleet.get_or_start(start_user_fleet)?;
        self.talk.answer_with_words(fleet, message, words)
    }

    pub fn watch_commands(
        &mut self,
        message: &str,
        commands: &[Value],
    ) -> Result<Vec<Value>, String> {
        let fleet = self.fleet.get_or_start(start_user_fleet)?;
        self.talk.answer_with_commands(fleet, message, commands)
    }

    pub fn hear_commands(
        &mut self,
        message: &str,
        commands: &[Value],
    ) -> Result<Vec<Value>, String> {
        let fleet = self.fleet.get_or_start(start_user_fleet)?;
        self.talk.hear_commands(fleet, message, commands)
    }

    pub fn read_last_words(&mut self) -> Result<String, String> {
        let fleet = self.fleet.get_or_start(start_user_fleet)?;
        self.talk.read_last_words(fleet)
    }

    pub fn list_items(&mut self, kind: &str) -> Result<Value, String> {
        let fleet = self.fleet()?;
        fleet.run(&list_command(fleet, kind))
    }

    pub fn find_saved_item(
        &mut self,
        kind: &str,
        label: &str,
    ) -> Result<Value, String> {
        find_item(kind, &self.list_items(kind)?, label)
    }

    pub fn save_item(
        &mut self,
        kind: &str,
        label: &str,
    ) -> Result<(), String> {
        let fleet = self.fleet()?;
        fleet.run(&create_command(fleet, kind, label)?)?;
        self.known_item = Some(NamedItem {
            kind: kind.to_owned(),
            label: label.to_owned(),
        });
        Ok(())
    }

    pub fn known_item(&self) -> Result<NamedItem, String> {
        let known_item = self.known_item.clone();
        known_item.ok_or_else(|| "the scenario names no item".to_owned())
    }

    pub fn outside_work(&self) -> Result<&OutsideWork, String> {
        let outside_work = self.outside_work.as_ref();
        outside_work.ok_or_else(|| "nobody works outside".to_owned())
    }

    pub fn add_open_page(&self, request: &str) -> Result<String, String> {
        let page = self.open_page.as_ref().ok_or("no page is open")?;
        Ok(format!(
            "{request}\n\n[Agon app] The user has this open: {page}"
        ))
    }

    pub fn find_or_create_place(
        &mut self,
        workspace_name: &str,
    ) -> Result<WorkPlace, String> {
        if let Some(place) = self.places.get(workspace_name) {
            return Ok(place.clone());
        }
        let fleet = self.fleet()?;
        let place = if workspace_name == USER_WORKSPACE_NAME {
            find_home(fleet)
        } else {
            let mut run = |command: &Value| fleet.run(command);
            create_place(&mut run, workspace_name, PROJECT_NAME)?
        };
        self.places.insert(workspace_name.to_owned(), place.clone());
        Ok(place)
    }

    pub fn find_task_agent(&self, title: &str) -> Result<TaskAgent, String> {
        let task_agent = self.task_agents.get(title).cloned();
        task_agent.ok_or_else(|| format!("no agent works on {title}"))
    }

    pub fn start_task_agent(
        &mut self,
        title: &str,
    ) -> Result<TaskAgent, String> {
        let runner_number = self.task_agents.len() + 1;
        let runner_name = format!("{TASK_RUNNER_PREFIX}{runner_number}");
        self.start_task_agent_on(title, &runner_name)
    }

    pub fn start_task_agent_on(
        &mut self,
        title: &str,
        runner_name: &str,
    ) -> Result<TaskAgent, String> {
        let home = find_home(self.fleet()?);
        self.start_task_agent_in(title, runner_name, &home)
    }

    pub fn start_task_agent_in(
        &mut self,
        title: &str,
        runner_name: &str,
        place: &WorkPlace,
    ) -> Result<TaskAgent, String> {
        let agent_number = self.task_agents.len() + 1;
        let key = format!("{AGENT_KEY_PREFIX}{agent_number}");
        let fleet = self.fleet()?;
        let workspace_id = &place.workspace_id;
        fleet.pair_machine_into(runner_name, RUNNER_ROLE, workspace_id)?;
        let mut task = describe_task(fleet, title, &key);
        task["workspace_id"] = json!(workspace_id);
        task["project_id"] = json!(place.project_id);
        let created = fleet.run(&json!({
            "command": "create_task",
            "start": "now",
            "task": task,
        }))?;
        let task_id = read_text(&created, "/id")?;
        let run_id = self.find_newest_run(&task_id)?;
        self.wait_for_run_status(&run_id, "running")?;
        let task_agent = TaskAgent { run_id, key };
        self.task_agents
            .insert(title.to_owned(), task_agent.clone());
        Ok(task_agent)
    }

    pub fn list_runs(&mut self, task_id: &str) -> Result<Vec<Value>, String> {
        let runs = self
            .fleet()?
            .run(&json!({ "command": "list_runs", "task_id": task_id }))?;
        Ok(runs.as_array().cloned().unwrap_or_default())
    }

    pub fn find_newest_run(
        &mut self,
        task_id: &str,
    ) -> Result<String, String> {
        let runs = self.list_runs(task_id)?;
        let newest_run = runs.iter().max_by_key(|run| run["number"].as_u64());
        let newest_run = newest_run.ok_or("the task has no run")?;
        read_text(newest_run, "/id")
    }

    pub fn wait_for_run_status(
        &mut self,
        run_id: &str,
        status: &str,
    ) -> Result<Value, String> {
        let fleet = self.fleet()?;
        wait_for(CLAIM_LIMIT, &format!("the run to be {status}"), || {
            let run = show_run(fleet, run_id)?;
            Ok((run["status"] == status).then_some(run))
        })
    }
}
