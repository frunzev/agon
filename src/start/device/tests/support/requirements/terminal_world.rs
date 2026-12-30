use std::collections::BTreeMap;
use std::fs;
use std::time::Duration;

use serde_json::{Value, json};

use crate::support::error_description::describe;
use crate::support::json_text::read_text;
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::fleet_on_demand::FleetOnDemand;
use crate::support::requirements::fleet_work::CLAIM_LIMIT;
use crate::support::requirements::project_files_world::wait_until_reachable;
use crate::support::requirements::watched_runs::WatchedRun;
use crate::support::simulated_engine::SimulatedEngine;
use crate::support::waiting::wait_for;

pub const TERMINAL_COLUMNS: u16 = 240;
pub const TERMINAL_ROWS: u16 = 24;
const CLOSING_LIMIT: Duration = Duration::from_secs(90);
const SHELL_PROFILE_NAME: &str = ".profile";
const ENTER_KEY: &str = "\r";

#[derive(Debug, Default)]
pub struct TerminalWorld {
    fleet: FleetOnDemand,
    pub terminals: BTreeMap<String, String>,
    pub last_runner: Option<String>,
    pub watched_run: Option<WatchedRun>,
    pub container_engine: Option<SimulatedEngine>,
    pub request_outcome: Option<Result<Value, String>>,
}

impl TerminalWorld {
    pub fn fleet(&mut self) -> Result<&mut Fleet, String> {
        self.fleet.get_or_start(Fleet::start)
    }

    pub fn pair_runner(&mut self, name: &str) -> Result<(), String> {
        let fleet = self.fleet()?;
        fleet.pair_runner(name)?;
        let home = fleet.runner(name)?.home.path();
        let profile = format!("hostname() {{ echo {name}; }}\n");
        fs::write(home.join(SHELL_PROFILE_NAME), profile).map_err(describe)?;
        wait_until_reachable(fleet, name)
    }

    pub fn open_terminal(&mut self, runner_name: &str) -> Result<(), String> {
        let fleet = self.fleet()?;
        let runner_id = fleet.runner(runner_name)?.device_id.clone();
        let opened = fleet.run(&describe_opening(&runner_id))?;
        self.keep_terminal(runner_name, &opened)
    }

    pub fn open_task_terminal(&mut self, title: &str) -> Result<(), String> {
        let watched = self.watched_run(title)?;
        let runner = self.fleet()?.runner(&watched.runner_name)?;
        let runner_id = runner.device_id.clone();
        let opening = describe_task_opening(&runner_id, &watched.run_id);
        let opened = self.fleet()?.run(&opening)?;
        self.keep_terminal(&watched.runner_name, &opened)
    }

    pub fn watched_run(&self, title: &str) -> Result<WatchedRun, String> {
        let watched = self.watched_run.clone();
        watched
            .filter(|watched| watched.title == title)
            .ok_or_else(|| format!("the task {title} does not run"))
    }

    pub fn last_runner(&self) -> Result<String, String> {
        self.last_runner.clone().ok_or_else(|| "no terminal".into())
    }

    pub fn type_line(
        &mut self,
        runner_name: &str,
        line: &str,
    ) -> Result<(), String> {
        let terminal_id = self.terminal_id(runner_name)?;
        self.fleet()?.run(&json!({
            "command": "type_terminal",
            "terminal_id": terminal_id,
            "keys": format!("{line}{ENTER_KEY}"),
        }))?;
        Ok(())
    }

    pub fn wait_for_line(
        &mut self,
        runner_name: &str,
        expected_line: &str,
    ) -> Result<(), String> {
        let terminal_id = self.terminal_id(runner_name)?;
        let read = json!({
            "command": "read_terminal",
            "terminal_id": terminal_id,
            "seen_version": 0,
        });
        let fleet = self.fleet()?;
        let description = format!("the terminal to show {expected_line}");
        wait_for(CLAIM_LIMIT, &description, || {
            let view = fleet.run(&read)?;
            let lines = view["lines"].as_array().cloned();
            let is_shown = lines
                .unwrap_or_default()
                .iter()
                .any(|line| line == expected_line);
            Ok(is_shown.then_some(()))
        })
    }

    pub fn wait_until_closed(
        &mut self,
        runner_name: &str,
    ) -> Result<(), String> {
        let read = json!({
            "command": "read_terminal",
            "terminal_id": self.terminal_id(runner_name)?,
            "seen_version": 0,
        });
        let fleet = self.fleet()?;
        wait_for(CLOSING_LIMIT, "the terminal to close", || {
            let view = fleet.run(&read)?;
            Ok((view["is_open"] == false).then_some(()))
        })
    }

    fn terminal_id(&self, runner_name: &str) -> Result<String, String> {
        let terminal_id = self.terminals.get(runner_name).cloned();
        terminal_id.ok_or_else(|| format!("{runner_name} has no terminal"))
    }

    fn keep_terminal(
        &mut self,
        runner_name: &str,
        opened: &Value,
    ) -> Result<(), String> {
        let terminal_id = read_text(opened, "/terminal_id")?;
        self.terminals.insert(runner_name.to_owned(), terminal_id);
        self.last_runner = Some(runner_name.to_owned());
        Ok(())
    }
}

pub fn describe_task_opening(runner_id: &str, run_id: &str) -> Value {
    json!({
        "command": "open_task_terminal",
        "runner_id": runner_id,
        "run_id": run_id,
        "columns": TERMINAL_COLUMNS,
        "rows": TERMINAL_ROWS,
    })
}

pub fn describe_opening(runner_id: &str) -> Value {
    json!({
        "command": "open_terminal",
        "runner_id": runner_id,
        "columns": TERMINAL_COLUMNS,
        "rows": TERMINAL_ROWS,
    })
}
