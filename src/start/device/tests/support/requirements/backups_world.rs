use std::collections::BTreeMap;
use std::time::Duration;

use agon_shared::encryption::DeviceIdentity;
use serde_json::{Value, json};

use crate::support::announcement_watching::WatchedAnnouncement;
use crate::support::git_origin::LOCAL_REPOSITORY_ADDRESS;
use crate::support::json_text::read_text;
use crate::support::requirements::approvals_world::NEVER_ASKING_POLICY;
use crate::support::requirements::backup_approval_steps::WaitingAgent;
use crate::support::requirements::backup_machines::{
    BackupMachine, pair_client,
};
use crate::support::requirements::backup_runner_steps::HeldWork;
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::hidden_name_steps::NamedFolder;
use crate::support::waiting::wait_for;

const COPY_LIMIT: Duration = Duration::from_secs(90);
const HOST_NAME: &str = "laptop";
const WORKSPACE_NAME: &str = "acme";
const PROJECT_NAME: &str = "acme-app";
const TASK_DETAILS: &str = "Keep it in every copy";
const NO_HOST: &str = "no machine hosts the app server";
pub const ACTIVE_STANDING: &str = "active";
pub const BACKUP_STANDING: &str = "backup";

#[derive(Debug)]
struct HostedWorkspace {
    host_name: String,
    workspace_id: String,
    project_id: String,
}

#[derive(Debug, Default)]
pub struct BackupsWorld {
    hosted: Option<HostedWorkspace>,
    machines: BTreeMap<String, BackupMachine>,
    is_observing: bool,
    pub runner_fleet: Option<Fleet>,
    pub refusal: Option<String>,
    pub earlier_copy: Option<Value>,
    pub chat_runs: BTreeMap<String, String>,
    pub held_work: BTreeMap<String, HeldWork>,
    pub waiting_agent: Option<WaitingAgent>,
    pub shown_pairing: Option<Value>,
    pub heard_announcements: Vec<WatchedAnnouncement>,
    pub named_folder: NamedFolder,
    pub helper: Option<DeviceIdentity>,
    pub left_out_hash: Option<String>,
}

impl BackupsWorld {
    pub fn start_observing(&mut self) {
        self.is_observing = true;
    }

    pub fn is_observing(&self) -> bool {
        self.is_observing
    }

    fn hosted(&self) -> Result<&HostedWorkspace, String> {
        self.hosted.as_ref().ok_or_else(|| NO_HOST.to_owned())
    }

    pub fn machine(&self, name: &str) -> Result<&BackupMachine, String> {
        self.machines
            .get(name)
            .ok_or_else(|| format!("{name} is not paired"))
    }

    pub fn machine_mut(
        &mut self,
        name: &str,
    ) -> Result<&mut BackupMachine, String> {
        self.machines
            .get_mut(name)
            .ok_or_else(|| format!("{name} is not paired"))
    }

    pub fn machine_names(&self) -> Vec<String> {
        self.machines.keys().cloned().collect()
    }

    pub fn workspace_id(&self) -> Result<&str, String> {
        Ok(&self.hosted()?.workspace_id)
    }

    pub fn host_name(&self) -> Result<String, String> {
        Ok(self.hosted()?.host_name.clone())
    }

    pub fn host(&self) -> Result<&BackupMachine, String> {
        self.machine(&self.hosted()?.host_name)
    }

    pub fn change_machine(
        &mut self,
        machine_name: &str,
        mut change: Value,
    ) -> Result<Value, String> {
        self.start_observing();
        let device_id = self.machine(machine_name)?.read_device_id()?;
        change["device_id"] = json!(device_id);
        self.host()?.run(&change)
    }

    pub fn move_host_to(&mut self, host_name: &str) -> Result<(), String> {
        let hosted = self.hosted.as_mut().ok_or(NO_HOST)?;
        host_name.clone_into(&mut hosted.host_name);
        Ok(())
    }

    pub fn host_on(&mut self, host_name: &str) -> Result<(), String> {
        let host = BackupMachine::start()?;
        let account = host.host_app_server(host_name, WORKSPACE_NAME)?;
        let workspace_id = read_text(&account, "/workspaces/0/id")?;
        let project = host.run(&json!({
            "command": "create_project",
            "workspace_id": workspace_id,
            "name": PROJECT_NAME,
            "repositories": [{
                "address": LOCAL_REPOSITORY_ADDRESS,
                "default_branch": "main",
                "agent_access": "push_after_approval",
            }],
        }))?;
        self.hosted = Some(HostedWorkspace {
            host_name: host_name.to_owned(),
            workspace_id,
            project_id: read_text(&project, "/id")?,
        });
        self.machines.insert(host_name.to_owned(), host);
        Ok(())
    }

    pub fn host_unless_hosted(&mut self) -> Result<(), String> {
        if self.hosted.is_none() {
            self.host_on(HOST_NAME)?;
        }
        Ok(())
    }

    pub fn pair(&mut self, machine_name: &str) -> Result<(), String> {
        let machine = BackupMachine::start()?;
        let workspace_id = &self.hosted()?.workspace_id;
        pair_client(self.host()?, &machine, machine_name, workspace_id)?;
        self.machines.insert(machine_name.to_owned(), machine);
        Ok(())
    }

    pub fn pair_unless_paired(
        &mut self,
        machine_name: &str,
    ) -> Result<(), String> {
        if !self.machines.contains_key(machine_name) {
            self.pair(machine_name)?;
        }
        Ok(())
    }

    pub fn start_backup_on(
        &mut self,
        machine_name: &str,
    ) -> Result<(), String> {
        self.pair_unless_paired(machine_name)?;
        let start = json!({ "command": "start_server_backup" });
        self.machine(machine_name)?.run(&start)?;
        self.wait_for_same_copy(machine_name)
    }

    pub fn save_task(&self, title: &str) -> Result<String, String> {
        self.save_task_from(&self.host_name()?, title)
    }

    pub fn save_task_from(
        &self,
        machine_name: &str,
        title: &str,
    ) -> Result<String, String> {
        let task = self.describe_titled_task(title)?;
        read_text(&self.machine(machine_name)?.run(&task)?, "/id")
    }

    pub fn save_described_task(
        &self,
        title: &str,
        details: &str,
        approval_policy: &str,
    ) -> Result<String, String> {
        let task = self.describe_task(title, details, approval_policy)?;
        read_text(&self.host()?.run(&task)?, "/id")
    }

    pub fn describe_titled_task(&self, title: &str) -> Result<Value, String> {
        self.describe_task(title, TASK_DETAILS, NEVER_ASKING_POLICY)
    }

    fn describe_task(
        &self,
        title: &str,
        details: &str,
        approval_policy: &str,
    ) -> Result<Value, String> {
        let hosted = self.hosted()?;
        Ok(json!({
            "command": "create_task",
            "start": "later",
            "task": {
                "workspace_id": hosted.workspace_id,
                "project_id": hosted.project_id,
                "title": title,
                "details": details,
                "doer": { "kind": "one_agent", "agent": "claude_code" },
                "runs_on": { "kind": "any_free_runner" },
                "agent_place": "local_process",
                "skills": [],
                "uses_automatic_skills": false,
                "approval_policy": approval_policy,
            },
        }))
    }

    pub fn wait_for_standing(
        &self,
        machine_name: &str,
        standing: &str,
    ) -> Result<(), String> {
        let machine = self.machine(machine_name)?;
        let description = format!("{machine_name} to be {standing}");
        wait_for(COPY_LIMIT, &description, || {
            let is_reached = machine.read_standing()? == standing;
            Ok(is_reached.then_some(()))
        })
    }

    pub fn require_standing(
        &self,
        machine_name: &str,
        expected_standing: &str,
    ) -> Result<(), String> {
        let standing = self.machine(machine_name)?.read_standing()?;
        if standing != expected_standing {
            return Err(format!("{machine_name} is now {standing}"));
        }
        Ok(())
    }

    pub fn wait_for_same_copy(
        &self,
        machine_name: &str,
    ) -> Result<(), String> {
        let host = self.host()?;
        let machine = self.machine(machine_name)?;
        let description = format!("{machine_name} to hold the same data");
        wait_for(COPY_LIMIT, &description, || {
            if !machine.holds_server_data() {
                return Ok(None);
            }
            let source = host.read_server_data()?;
            let copy = machine.read_server_data()?;
            let is_same = source["revision"] == copy["revision"]
                && source["audit_log"] == copy["audit_log"];
            Ok(is_same.then_some(()))
        })
    }

    pub fn wait_for_task_on(
        &self,
        machine_name: &str,
        title: &str,
    ) -> Result<(), String> {
        let machine = self.machine(machine_name)?;
        let description = format!("{machine_name} to hold the task {title}");
        let list_tasks = json!({
            "command": "list_tasks",
            "workspace_id": self.workspace_id()?,
        });
        wait_for(COPY_LIMIT, &description, || {
            let Ok(listing) = machine.run(&list_tasks) else {
                return Ok(None);
            };
            let held_tasks = &machine.read_server_data()?["tasks"];
            Ok(holds_task(held_tasks, &listing, title).then_some(()))
        })
    }
}

fn holds_task(held_tasks: &Value, listing: &Value, title: &str) -> bool {
    let mut listed = listing["tasks"].as_array().into_iter().flatten();
    listed.any(|entry| {
        let task_id = entry["task"]["id"].as_str().unwrap_or_default();
        entry["task"]["title"] == title && !held_tasks[task_id].is_null()
    })
}
