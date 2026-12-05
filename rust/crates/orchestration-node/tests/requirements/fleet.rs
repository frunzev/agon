use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use orchestration_node::node_runtime::NodeRuntime;
use orchestration_server::{Clock, SystemClock};
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::fleet_machines::{FleetRunner, MachineFolders, PendingJoin};
use crate::fleet_origin::{LOCAL_REPOSITORY_ADDRESS, create_local_origin};
use crate::fleet_server::FleetServer;
use crate::fleet_text::{describe, read_success, read_text};
use crate::runner_process::{RunnerFolders, RunnerProcess};

pub const CLIENT_DEVICE_NAME: &str = "air-laptop";
const RUNNER_ROLE: &str = "runner";
pub const WORKSPACE_NAME: &str = "acme";
const PROJECT_NAME: &str = "acme-app";

#[derive(Debug)]
pub struct Fleet {
    pub server: FleetServer,
    pub workspace_id: String,
    pub project_id: String,
    pub records: TempDir,
    pub runners: BTreeMap<String, FleetRunner>,
    client: NodeRuntime,
    client_data: TempDir,
    origin_root: TempDir,
}

impl Fleet {
    pub fn start() -> Result<Self, String> {
        Self::start_with_client(CLIENT_DEVICE_NAME)
    }

    pub fn start_with_client(client_name: &str) -> Result<Self, String> {
        Self::start_with(client_name, WORKSPACE_NAME, Arc::new(SystemClock))
    }

    pub fn start_with(
        client_name: &str,
        workspace_name: &str,
        server_clock: Arc<dyn Clock>,
    ) -> Result<Self, String> {
        let server = FleetServer::start_with_clock(server_clock)?;
        let client_data = TempDir::new().map_err(describe)?;
        let configuration = json!({
            "data_directory": client_data.path(),
            "identity_store": "file",
            "peer_relay": "disabled",
            "runner": "off",
        });
        let client = NodeRuntime::start(&configuration.to_string())
            .map_err(describe)?;
        let account = run_on(
            &client,
            &json!({
                "command": "create_account",
                "server_address": server.address,
                "setup_code": server.read_setup_code()?,
                "device_name": client_name,
                "role": "client",
                "workspace_name": workspace_name,
            }),
        )?;
        let workspace_id = read_text(&account, "/workspaces/0/id")?;

        let origin_root = TempDir::new().map_err(describe)?;
        create_local_origin(origin_root.path())?;
        let project = run_on(
            &client,
            &json!({
                "command": "create_project",
                "workspace_id": workspace_id,
                "name": PROJECT_NAME,
                "repositories": [{
                    "address": LOCAL_REPOSITORY_ADDRESS,
                    "default_branch": "main",
                    "agent_access": "read_only",
                }],
            }),
        )?;
        let project_id = read_text(&project, "/id")?;

        Ok(Self {
            server,
            workspace_id,
            project_id,
            records: TempDir::new().map_err(describe)?,
            runners: BTreeMap::new(),
            client,
            client_data,
            origin_root,
        })
    }

    pub fn run(&self, command: &Value) -> Result<Value, String> {
        run_on(&self.client, command)
    }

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

    pub fn start_joining(
        &self,
        name: &str,
        role: &str,
    ) -> Result<PendingJoin, String> {
        let folders = MachineFolders::create()?;
        let mut process = RunnerProcess::start(
            self.describe_folders(folders.data.path(), folders.home.path()),
        )?;
        let session = self.start_pairing_session()?;
        let joining = process.run(&json!({
            "command": "join_with_code",
            "server_address": self.server.address,
            "code": read_text(&session, "/display_code")?,
            "device_name": name,
            "role": role,
        }))?;
        let request = self.run(&json!({
            "command": "pairing_request",
            "code": session["code"],
        }))?;
        let status = process.run(&json!({ "command": "join_status" }))?;
        let pairing_replies = vec![session.clone(), joining, request, status];
        Ok(PendingJoin {
            name: name.to_owned(),
            folders,
            process,
            session,
            pairing_replies,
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
            mut process,
            session,
            mut pairing_replies,
        } = pending;
        let approval = self.run(&json!({
            "command": "approve_pairing",
            "code": session["code"],
            "workspace_ids": [workspace_id],
        }))?;
        let status = process.run(&json!({ "command": "join_status" }))?;
        if status["state"] != "approved" {
            return Err(format!("the join of {name} ended as {status}"));
        }
        let device_id = read_text(&status, "/device/id")?;
        pairing_replies.extend([approval, status]);
        let runner = FleetRunner {
            device_id,
            data: folders.data,
            home: folders.home,
            pairing_replies,
            process: Some(process),
        };
        self.runners.insert(name, runner);
        Ok(())
    }

    fn describe_folders<'folders>(
        &'folders self,
        runner_data: &'folders Path,
        home: &'folders Path,
    ) -> RunnerFolders<'folders> {
        RunnerFolders {
            runner_data,
            home,
            origin_root: self.origin_root.path(),
            records: self.records.path(),
        }
    }

    pub fn restart_machine(&mut self, name: &str) -> Result<(), String> {
        let runner = self.runner(name)?;
        let folders =
            self.describe_folders(runner.data.path(), runner.home.path());
        let process = RunnerProcess::start(folders)?;
        self.runner_mut(name)?.process = Some(process);
        Ok(())
    }

    pub fn run_on_machine(
        &mut self,
        name: &str,
        command: &Value,
    ) -> Result<Value, String> {
        let runner = self.runner_mut(name)?;
        let process = runner
            .process
            .as_mut()
            .ok_or_else(|| format!("the machine {name} is not running"))?;
        process.run(command)
    }

    pub fn start_pairing_session(&self) -> Result<Value, String> {
        self.run(&json!({ "command": "start_pairing" }))
    }

    pub fn runner(&self, name: &str) -> Result<&FleetRunner, String> {
        self.runners
            .get(name)
            .ok_or_else(|| format!("the runner {name} is not paired"))
    }

    pub fn runner_mut(
        &mut self,
        name: &str,
    ) -> Result<&mut FleetRunner, String> {
        self.runners
            .get_mut(name)
            .ok_or_else(|| format!("the runner {name} is not paired"))
    }

    pub fn runner_data_folder(&self, name: &str) -> Result<PathBuf, String> {
        Ok(self.runner(name)?.data.path().to_path_buf())
    }

    pub fn records_folder(&self) -> &Path {
        self.records.path()
    }

    pub fn client_data_folder(&self) -> &Path {
        self.client_data.path()
    }
}

fn run_on(client: &NodeRuntime, command: &Value) -> Result<Value, String> {
    let reply_text = client.handle_command(&command.to_string());
    let reply: Value = serde_json::from_str(&reply_text).map_err(describe)?;
    read_success(&reply)
}
