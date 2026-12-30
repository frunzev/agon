use std::process::Command;

use agon_modules::tasks::LONGEST_TYPED_TEXT;
use serde_json::{Value, json};

use crate::support::error_description::describe;
use crate::support::json_text::read_text;
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::fleet_work::CLAIM_LIMIT;
use crate::support::requirements::project_files_world::run_as;
use crate::support::requirements::terminal_world::describe_opening;
use crate::support::waiting::wait_for;

const PROCESS_LINE_START: &str = "shell-process-";
const ENTER_KEY: &str = "\r";
const SIGNAL_PROGRAM: &str = "kill";
const PROBE_ONLY: &str = "-0";

#[derive(Clone, Debug)]
pub struct OpenedShell {
    pub reader: String,
    pub terminal_id: String,
}

pub fn choose_terminals(
    fleet: &mut Fleet,
    runner_name: &str,
    allowed: bool,
) -> Result<(), String> {
    let choosing = json!({
        "command": "choose_computer_permission",
        "permission": "open_terminals",
        "allowed": allowed,
    });
    fleet.run_on_machine(runner_name, &choosing)?;
    Ok(())
}

impl OpenedShell {
    pub fn open(
        fleet: &mut Fleet,
        reader: &str,
        runner_name: &str,
    ) -> Result<Self, String> {
        choose_terminals(fleet, runner_name, true)?;
        let runner_id = fleet.runner(runner_name)?.device_id.clone();
        Self::open_with(fleet, reader, &describe_opening(&runner_id))
    }

    pub fn open_with(
        fleet: &mut Fleet,
        reader: &str,
        opening: &Value,
    ) -> Result<Self, String> {
        let opened = run_as(fleet, reader, opening)?;
        Ok(Self {
            reader: reader.to_owned(),
            terminal_id: read_text(&opened, "/terminal_id")?,
        })
    }

    pub fn type_line(
        &self,
        fleet: &mut Fleet,
        line: &str,
    ) -> Result<(), String> {
        self.type_keys(fleet, &format!("{line}{ENTER_KEY}"))
    }

    pub fn type_keys(
        &self,
        fleet: &mut Fleet,
        keys: &str,
    ) -> Result<(), String> {
        let typing = json!({
            "command": "type_terminal",
            "terminal_id": self.terminal_id,
            "keys": keys,
        });
        run_as(fleet, &self.reader, &typing)?;
        Ok(())
    }

    pub fn type_too_much(&self, fleet: &mut Fleet) -> Result<(), String> {
        self.type_keys(fleet, &"x".repeat(LONGEST_TYPED_TEXT + 1))
    }

    pub fn resize(
        &self,
        fleet: &mut Fleet,
        columns: u16,
        rows: u16,
    ) -> Result<(), String> {
        let resizing = json!({
            "command": "resize_terminal",
            "terminal_id": self.terminal_id,
            "columns": columns,
            "rows": rows,
        });
        run_as(fleet, &self.reader, &resizing)?;
        Ok(())
    }

    pub fn close(&self, fleet: &mut Fleet) -> Result<(), String> {
        let closing = json!({
            "command": "close_terminal",
            "terminal_id": self.terminal_id,
        });
        run_as(fleet, &self.reader, &closing)?;
        Ok(())
    }

    pub fn read(&self, fleet: &mut Fleet) -> Result<Value, String> {
        let reading = json!({
            "command": "read_terminal",
            "terminal_id": self.terminal_id,
            "seen_version": 0,
        });
        run_as(fleet, &self.reader, &reading)
    }

    pub fn wait_for_line_starting_with(
        &self,
        fleet: &mut Fleet,
        line_start: &str,
    ) -> Result<String, String> {
        let description = format!("a line that starts with {line_start}");
        wait_for(CLAIM_LIMIT, &description, || {
            let view = self.read(fleet)?;
            let lines: Vec<String> =
                serde_json::from_value(view["lines"].clone())
                    .map_err(describe)?;
            Ok(lines.into_iter().find(|line| line.starts_with(line_start)))
        })
    }

    pub fn wait_for_end(&self, fleet: &mut Fleet) -> Result<Value, String> {
        wait_for(CLAIM_LIMIT, "the terminal to end", || {
            let view = self.read(fleet)?;
            Ok((view["is_open"] == false).then_some(view))
        })
    }

    pub fn read_process_id(
        &self,
        fleet: &mut Fleet,
    ) -> Result<String, String> {
        self.type_line(fleet, &format!("echo {PROCESS_LINE_START}$$"))?;
        let line =
            self.wait_for_line_starting_with(fleet, PROCESS_LINE_START)?;
        Ok(line.replacen(PROCESS_LINE_START, "", 1))
    }
}

pub fn is_process_running(process_id: &str) -> Result<bool, String> {
    let probing = Command::new(SIGNAL_PROGRAM)
        .args([PROBE_ONLY, process_id])
        .output()
        .map_err(describe)?;
    Ok(probing.status.success())
}

pub fn wait_until_process_ends(process_id: &str) -> Result<(), String> {
    wait_for(CLAIM_LIMIT, "the process to end", || {
        let is_running = is_process_running(process_id)?;
        Ok((!is_running).then_some(()))
    })
}
