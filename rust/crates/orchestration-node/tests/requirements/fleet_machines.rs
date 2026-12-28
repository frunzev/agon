use serde_json::{Value, json};
use tempfile::TempDir;

use crate::fleet_text::describe;
use crate::runner_process::RunnerProcess;
use crate::words_confirmation::confirm_words_of;

#[derive(Debug)]
pub struct MachineFolders {
    pub data: TempDir,
    pub home: TempDir,
}

impl MachineFolders {
    pub fn create() -> Result<Self, String> {
        Ok(Self {
            data: TempDir::new().map_err(describe)?,
            home: TempDir::new().map_err(describe)?,
        })
    }
}

#[derive(Debug)]
pub struct FleetRunner {
    pub device_id: String,
    pub data: TempDir,
    pub home: TempDir,
    pub labels: Vec<String>,
    pub process: Option<RunnerProcess>,
}

impl FleetRunner {
    pub fn quit(&mut self) -> Result<(), String> {
        let process = self.process.take().ok_or("the app is not open")?;
        process.quit()
    }

    pub fn kill(&mut self) {
        if let Some(process) = self.process.take() {
            process.kill();
        }
    }

    pub fn process_id(&self) -> Option<u32> {
        self.process.as_ref().map(RunnerProcess::process_id)
    }

    pub fn is_alive(&self) -> bool {
        self.process.is_some()
    }
}

#[derive(Debug)]
pub struct StartedMachine {
    pub name: String,
    pub folders: MachineFolders,
    pub labels: Vec<String>,
    pub process: RunnerProcess,
}

#[derive(Debug)]
pub struct PendingJoin {
    pub name: String,
    pub folders: MachineFolders,
    pub labels: Vec<String>,
    pub process: RunnerProcess,
    pub session: Value,
}

impl PendingJoin {
    pub fn confirm_words(&mut self) -> Result<(), String> {
        let shown = self.process.run(&json!({ "command": "join_status" }))?;
        self.process.run(&confirm_words_of(&shown))?;
        Ok(())
    }

    pub fn read_join_state(&mut self) -> Result<Value, String> {
        let status = self.process.run(&json!({ "command": "join_status" }))?;
        Ok(status["state"].clone())
    }
}
