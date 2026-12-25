use serde_json::json;

use crate::fleet::Fleet;
use crate::fleet_machines::{
    FleetRunner, MachineFolders, PendingJoin, StartedMachine,
};
use crate::fleet_text::read_text;
use crate::runner_process::{
    RunnerFolders, RunnerProcess, STANDARD_RUNNER_LABEL,
};

const RUNNER_ROLE: &str = "runner";

impl Fleet {
    pub fn pair_runner(&mut self, name: &str) -> Result<(), String> {
        self.pair_machine(name, RUNNER_ROLE)
    }

    pub fn pair_machine(
        &mut self,
        name: &str,
        role: &str,
    ) -> Result<(), String> {
        let workspace_id = self.workspace_id.clone();
        self.pair_machine_into(name, role, &workspace_id)
    }

    pub fn pair_machine_into(
        &mut self,
        name: &str,
        role: &str,
        workspace_id: &str,
    ) -> Result<(), String> {
        if self.runners.contains_key(name) {
            return Ok(());
        }
        let pending = self.start_joining(name, role)?;
        self.approve_join(pending, workspace_id)
    }

    pub fn pair_runner_with_labels(
        &mut self,
        name: &str,
        labels: &[String],
    ) -> Result<(), String> {
        if self.runners.contains_key(name) {
            return Ok(());
        }
        let pending =
            self.start_joining_with_labels(name, RUNNER_ROLE, labels)?;
        let workspace_id = self.workspace_id.clone();
        self.approve_join(pending, &workspace_id)
    }

    pub fn start_joining(
        &self,
        name: &str,
        role: &str,
    ) -> Result<PendingJoin, String> {
        let standard_labels = [STANDARD_RUNNER_LABEL.to_owned()];
        self.start_joining_with_labels(name, role, &standard_labels)
    }

    fn start_joining_with_labels(
        &self,
        name: &str,
        role: &str,
        labels: &[String],
    ) -> Result<PendingJoin, String> {
        let folders = MachineFolders::create()?;
        let process = RunnerProcess::start(
            self.describe_folders(folders.data.path(), folders.home.path()),
            labels,
        )?;
        let machine = StartedMachine {
            name: name.to_owned(),
            folders,
            labels: labels.to_vec(),
            process,
        };
        self.ask_to_join(machine, role)
    }

    pub fn start_joining_again(
        &self,
        name: &str,
        role: &str,
        earlier: &FleetRunner,
    ) -> Result<PendingJoin, String> {
        let folders = MachineFolders::create()?;
        let reinstalled_folders = RunnerFolders {
            identity: earlier.data.path(),
            ..self.describe_folders(folders.data.path(), folders.home.path())
        };
        let process =
            RunnerProcess::start(reinstalled_folders, &earlier.labels)?;
        let machine = StartedMachine {
            name: name.to_owned(),
            folders,
            labels: earlier.labels.clone(),
            process,
        };
        self.ask_to_join(machine, role)
    }

    fn ask_to_join(
        &self,
        machine: StartedMachine,
        role: &str,
    ) -> Result<PendingJoin, String> {
        let StartedMachine {
            name,
            folders,
            labels,
            mut process,
        } = machine;
        let session = self.start_pairing_session()?;
        process.run(&json!({
            "command": "join_with_code",
            "server_address": self.server.address,
            "code": read_text(&session, "/display_code")?,
            "device_name": name,
            "role": role,
        }))?;
        self.run(&json!({
            "command": "pairing_request",
            "code": session["code"],
        }))?;
        process.run(&json!({ "command": "join_status" }))?;
        Ok(PendingJoin {
            name,
            folders,
            labels,
            process,
            session,
        })
    }

    pub fn approve_join(
        &mut self,
        pending: PendingJoin,
        workspace_id: &str,
    ) -> Result<(), String> {
        let PendingJoin {
            name,
            folders,
            labels,
            mut process,
            session,
        } = pending;
        self.run(&json!({
            "command": "approve_pairing",
            "code": session["code"],
            "workspace_ids": [workspace_id],
        }))?;
        let status = process.run(&json!({ "command": "join_status" }))?;
        if status["state"] != "approved" {
            return Err(format!("the join of {name} ended as {status}"));
        }
        let device_id = read_text(&status, "/device/id")?;
        let runner = FleetRunner {
            device_id,
            data: folders.data,
            home: folders.home,
            labels,
            process: Some(process),
        };
        self.runners.insert(name, runner);
        Ok(())
    }
}
