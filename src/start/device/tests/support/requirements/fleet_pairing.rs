use serde_json::{Value, json};

use crate::support::json_text::read_text;
use crate::support::requirements::agent_programs::install_program;
use crate::support::requirements::container_network_steps::ENGINE_PROGRAMS;
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::fleet_machines::{
    FleetRunner, MachineFolders, PendingJoin, StartedMachine,
};
use crate::support::requirements::runner_process::{
    RunnerFolders, RunnerProcess, STANDARD_RUNNER_LABEL,
};
use crate::support::requirements::starting_turns::StartingTurn;

pub const RUNNER_ROLE: &str = "runner";
const CLIENT_ROLE: &str = "client";
const OTHER_WORKSPACE_NAME: &str = "other-place";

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

    pub fn pair_client_elsewhere(&mut self, name: &str) -> Result<(), String> {
        let other_workspace = self.run(&json!({
            "command": "create_workspace",
            "name": OTHER_WORKSPACE_NAME,
        }))?;
        let other_workspace_id = read_text(&other_workspace, "/id")?;
        self.pair_machine_into(name, CLIENT_ROLE, &other_workspace_id)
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

    pub fn start_joining_unconfirmed(
        &self,
        name: &str,
        role: &str,
    ) -> Result<PendingJoin, String> {
        let standard_labels = [STANDARD_RUNNER_LABEL.to_owned()];
        let machine = self.start_machine(name, &standard_labels)?;
        self.ask_without_confirming(machine, role)
    }

    pub fn try_code(
        &self,
        name: &str,
        role: &str,
        session: &Value,
    ) -> Result<Value, String> {
        let standard_labels = [STANDARD_RUNNER_LABEL.to_owned()];
        let mut machine = self.start_machine(name, &standard_labels)?;
        self.send_join_request(&mut machine, role, session)
    }

    fn start_joining_with_labels(
        &self,
        name: &str,
        role: &str,
        labels: &[String],
    ) -> Result<PendingJoin, String> {
        let machine = self.start_machine(name, labels)?;
        self.ask_to_join(machine, role)
    }

    fn start_machine(
        &self,
        name: &str,
        labels: &[String],
    ) -> Result<StartedMachine, String> {
        let _turn = StartingTurn::wait_for_one();
        let folders = MachineFolders::create()?;
        if let Some(script) = &self.engine_script {
            for engine in ENGINE_PROGRAMS {
                install_program(folders.home.path(), engine, script)?;
            }
        }
        let process = RunnerProcess::start(
            self.describe_folders(folders.data.path(), folders.home.path()),
            labels,
            self.slot_capacity,
            self.claim_seconds,
        )?;
        Ok(StartedMachine {
            name: name.to_owned(),
            folders,
            labels: labels.to_vec(),
            process,
        })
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
        let process = RunnerProcess::start(
            reinstalled_folders,
            &earlier.labels,
            self.slot_capacity,
            self.claim_seconds,
        )?;
        let machine = StartedMachine {
            name: name.to_owned(),
            folders,
            labels: earlier.labels.clone(),
            process,
        };
        self.ask_to_join(machine, role)
    }

    pub fn ask_once_more(
        &self,
        ended: PendingJoin,
        role: &str,
    ) -> Result<PendingJoin, String> {
        let machine = StartedMachine {
            name: ended.name,
            folders: ended.folders,
            labels: ended.labels,
            process: ended.process,
        };
        self.ask_to_join(machine, role)
    }

    fn ask_to_join(
        &self,
        machine: StartedMachine,
        role: &str,
    ) -> Result<PendingJoin, String> {
        let mut pending = self.ask_without_confirming(machine, role)?;
        pending.confirm_words()?;
        Ok(pending)
    }

    fn ask_without_confirming(
        &self,
        mut machine: StartedMachine,
        role: &str,
    ) -> Result<PendingJoin, String> {
        let session = self.start_pairing_session()?;
        self.send_join_request(&mut machine, role, &session)?;
        self.run(&json!({
            "command": "pairing_request",
            "code": session["code"],
        }))?;
        Ok(PendingJoin {
            name: machine.name,
            folders: machine.folders,
            labels: machine.labels,
            process: machine.process,
            session,
        })
    }

    fn send_join_request(
        &self,
        machine: &mut StartedMachine,
        role: &str,
        session: &Value,
    ) -> Result<Value, String> {
        machine.process.run(&json!({
            "command": "join_with_code",
            "server_address": self.server.address,
            "code": read_text(session, "/display_code")?,
            "device_name": machine.name,
            "role": role,
        }))
    }

    pub fn approve_session(
        &self,
        session: &Value,
        workspace_id: &str,
    ) -> Result<(), String> {
        self.run(&json!({
            "command": "approve_pairing",
            "code": session["code"],
            "workspace_ids": [workspace_id],
        }))?;
        Ok(())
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
        self.approve_session(&session, workspace_id)?;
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
