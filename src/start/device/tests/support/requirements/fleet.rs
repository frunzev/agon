use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use agon_modules::devices::NodeConfiguration;
use agon_shared::clock::{Clock, SystemClock};
use agon_start_device::node_runtime::NodeRuntime;
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::support::error_description::describe;
use crate::support::git_origin::{
    LOCAL_REPOSITORY_ADDRESS, create_local_origin,
};
use crate::support::json_text::read_text;
use crate::support::reply_success::read_success;
use crate::support::requirements::approvals_world::NEVER_ASKING_POLICY;
use crate::support::requirements::fleet_machines::FleetRunner;
use crate::support::requirements::fleet_server::FleetServer;
use crate::support::requirements::runner_process::{
    RUNNER_CLAIM_SECONDS, RunnerFolders, RunnerProcess,
    STANDARD_SLOT_CAPACITY, StartingPlace,
};
use crate::support::requirements::starting_turns::StartingTurn;

pub const CLIENT_DEVICE_NAME: &str = "air-laptop";
pub const WORKSPACE_NAME: &str = "acme";
const THIS_COMPUTER_PLACE: &str = "local_process";
const PROJECT_NAME: &str = "acme-app";

#[derive(Debug)]
pub struct Fleet {
    pub server: FleetServer,
    pub workspace_id: String,
    pub project_id: String,
    pub records: TempDir,
    pub runners: BTreeMap<String, FleetRunner>,
    pub agent_place: &'static str,
    pub approval_policy: &'static str,
    pub slot_capacity: u32,
    pub claim_seconds: u64,
    pub starting_place: StartingPlace,
    pub engine_script: Option<String>,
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
        let _turn = StartingTurn::wait_for_one();
        let server = FleetServer::start_with_clock(server_clock)?;
        let client_data = TempDir::new().map_err(describe)?;
        let configuration = json!({
            "data_directory": client_data.path(),
            "machine_identity": { "named": client_data.path() },
            "identity_store": "file",
            "link_network": "this_computer",
            "runner": "off",
        });
        let client = NodeConfiguration::from_json(&configuration.to_string())
            .and_then(|choices| NodeRuntime::start_on_hardware(&choices, None))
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
            agent_place: THIS_COMPUTER_PLACE,
            approval_policy: NEVER_ASKING_POLICY,
            slot_capacity: STANDARD_SLOT_CAPACITY,
            claim_seconds: RUNNER_CLAIM_SECONDS,
            starting_place: StartingPlace::default(),
            engine_script: None,
            client,
            client_data,
            origin_root,
        })
    }

    pub fn run(&self, command: &Value) -> Result<Value, String> {
        run_on(&self.client, command)
    }

    pub fn describe_folders<'folders>(
        &'folders self,
        runner_data: &'folders Path,
        home: &'folders Path,
    ) -> RunnerFolders<'folders> {
        RunnerFolders {
            identity: runner_data,
            runner_data,
            home,
            origin_root: self.origin_root.path(),
            records: self.records.path(),
            starting_place: self.starting_place,
        }
    }

    pub fn restart_machine(&mut self, name: &str) -> Result<(), String> {
        let process = self.start_process_of(self.runner(name)?)?;
        self.runner_mut(name)?.process = Some(process);
        Ok(())
    }

    pub fn start_process_of(
        &self,
        runner: &FleetRunner,
    ) -> Result<RunnerProcess, String> {
        let folders =
            self.describe_folders(runner.data.path(), runner.home.path());
        RunnerProcess::start(
            folders,
            &runner.labels,
            self.slot_capacity,
            self.claim_seconds,
        )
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

    pub fn origin_folder(&self, address: &str) -> PathBuf {
        self.origin_root.path().join(address)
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
