use std::collections::BTreeMap;
use std::sync::Arc;

use orchestration_server::SystemClock;
use serde_json::{Value, json};

use crate::agon_items::{
    TASK_KIND, create_command, describe_task, find_item, list_command,
};
use crate::agon_talk::AgonTalk;
use crate::fleet::{CLIENT_DEVICE_NAME, Fleet};
use crate::fleet_on_demand::FleetOnDemand;
use crate::fleet_text::read_text;
use crate::fleet_work::{CLAIM_LIMIT, show_run};
use crate::waiting::wait_for;

const USER_WORKSPACE_NAME: &str = "home";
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
    talk: AgonTalk,
    pub task_agents: BTreeMap<String, TaskAgent>,
    pub known_item: Option<NamedItem>,
    pub open_page: Option<Value>,
    pub expected_change: Option<(String, Value)>,
    pub read_answer: Option<String>,
    pub app_commands: Vec<Value>,
}

fn start_user_fleet() -> Result<Fleet, String> {
    Fleet::start_with(
        CLIENT_DEVICE_NAME,
        USER_WORKSPACE_NAME,
        Arc::new(SystemClock),
    )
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
        let agent_number = self.task_agents.len() + 1;
        let key = format!("{AGENT_KEY_PREFIX}{agent_number}");
        let fleet = self.fleet()?;
        fleet.pair_runner(runner_name)?;
        fleet.run(&json!({
            "command": "create_task",
            "start": "now",
            "task": describe_task(fleet, title, &key),
        }))?;
        let task = self.find_saved_item(TASK_KIND, title)?;
        let task_id = read_text(&task, "/id")?;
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
