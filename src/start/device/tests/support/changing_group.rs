use std::time::Duration;

use agon_modules::workspaces::WorkspaceKeyring;
use serde_json::{Value, json};

use crate::support::client_pairing::{JoiningClient, pair_in_role};
use crate::support::command_builders::{
    PreparedWorkspace, create_task_command, prepare_workspace,
};
use crate::support::kept_keys::{
    copy_kept_keys, is_key_change_asked, list_opened, list_stored_details,
};
use crate::support::test_device::{TestDevice, read_device_id};
use crate::support::waiting::wait_for;

pub const CLIENT_ROLE: &str = "client";
pub const RUNNER_ROLE: &str = "runner";
const TAKE_OUT: &str = "remove_device_from_workspace";
const ADD: &str = "add_device_to_workspace";
const KEY_CHANGE_LIMIT: Duration = Duration::from_secs(120);

#[derive(Debug)]
pub struct Member {
    pub device: TestDevice,
    pub device_id: String,
    pub name: String,
    pub role: &'static str,
}

#[derive(Debug)]
pub struct Departed {
    pub name: String,
    pub keyring: WorkspaceKeyring,
    pub readable: Vec<String>,
    pub waiting_member: Option<Member>,
}

#[derive(Debug)]
pub struct ChangingGroup {
    pub prepared: PreparedWorkspace,
    pub members: Vec<Member>,
    pub departed: Vec<Departed>,
    pub written: Vec<String>,
}

pub fn revoke_on(device: &TestDevice, target_id: &str) -> Result<(), String> {
    device.run(&json!({
        "command": "revoke_device",
        "device_id": target_id,
    }))?;
    Ok(())
}

impl ChangingGroup {
    pub fn start() -> Result<Self, String> {
        Ok(Self {
            prepared: prepare_workspace()?,
            members: Vec::new(),
            departed: Vec::new(),
            written: Vec::new(),
        })
    }

    pub fn join(&mut self, role: &'static str) -> Result<(), String> {
        self.join_as(role, role)
    }

    pub fn join_as(
        &mut self,
        name: &str,
        role: &'static str,
    ) -> Result<(), String> {
        let device = TestDevice::start()?;
        let joining = JoiningClient {
            name,
            server_address: &self.prepared.server.address,
            workspace_id: &self.prepared.workspace_id,
        };
        pair_in_role(
            &|command| self.prepared.device.run(command),
            &|command| device.run(command),
            &joining,
            role,
        )?;
        self.members.push(Member {
            device_id: read_device_id(&device)?,
            device,
            name: name.to_owned(),
            role,
        });
        Ok(())
    }

    pub fn write(&mut self) -> Result<(), String> {
        let details = format!("written as number {}", self.written.len());
        self.write_text(&details)
    }

    pub fn write_text(&mut self, details: &str) -> Result<(), String> {
        self.write_on(&self.prepared.device, details)?;
        self.written.push(details.to_owned());
        Ok(())
    }

    pub fn write_on(
        &self,
        device: &TestDevice,
        details: &str,
    ) -> Result<(), String> {
        device.run(&create_task_command(
            &self.prepared.workspace_id,
            &self.prepared.project_id,
            details,
        ))?;
        Ok(())
    }

    pub fn find_member(&self, name: &str) -> Result<usize, String> {
        self.members
            .iter()
            .position(|member| member.name == name)
            .ok_or_else(|| format!("{name} is not in the workspace"))
    }

    pub fn revoke(&mut self, position: usize) -> Result<(), String> {
        let member = self.let_go(position)?;
        revoke_on(&self.prepared.device, &member.device_id)
    }

    pub fn take_out_on(
        &mut self,
        position: usize,
        caller_name: &str,
    ) -> Result<(), String> {
        let member = self.let_go(position)?;
        let caller = &self.members[self.find_member(caller_name)?];
        caller
            .device
            .run(&self.membership_command(TAKE_OUT, &member))?;
        self.keep_waiting(member);
        self.wait_for_new_key()
    }

    pub fn take_out(&mut self, position: usize) -> Result<(), String> {
        let member = self.let_go(position)?;
        self.prepared
            .device
            .run(&self.membership_command(TAKE_OUT, &member))?;
        self.keep_waiting(member);
        Ok(())
    }

    pub fn leave_by_itself(&mut self, position: usize) -> Result<(), String> {
        let member = self.let_go(position)?;
        member
            .device
            .run(&self.membership_command(TAKE_OUT, &member))?;
        self.keep_waiting(member);
        self.wait_for_new_key()
    }

    pub fn wait_for_new_key(&self) -> Result<(), String> {
        let server_folder = self.prepared.server.data_folder();
        wait_for(KEY_CHANGE_LIMIT, "the new workspace key", || {
            Ok((!is_key_change_asked(server_folder)?).then_some(()))
        })
    }

    pub fn come_back(&mut self) -> Result<(), String> {
        let mut waiting = self.departed.iter_mut();
        let returning = waiting.find_map(|left| left.waiting_member.take());
        let Some(member) = returning else {
            return Ok(());
        };
        let command = self.membership_command(ADD, &member);
        self.prepared.device.run(&command)?;
        self.members.push(member);
        Ok(())
    }

    pub fn read_on(&self, member: &Member) -> Result<Vec<String>, String> {
        member.device.run(&json!({ "command": "status" }))?;
        self.read_with(&member.device)
    }

    pub fn read_with(
        &self,
        device: &TestDevice,
    ) -> Result<Vec<String>, String> {
        let keyring = copy_kept_keys(device.data_directory.path())?;
        self.read_stored(&keyring)
    }

    pub fn read_stored(
        &self,
        keyring: &WorkspaceKeyring,
    ) -> Result<Vec<String>, String> {
        let stored = list_stored_details(self.prepared.server.data_folder())?;
        Ok(list_opened(keyring, &stored))
    }

    fn let_go(&mut self, position: usize) -> Result<Member, String> {
        let member = self.members.remove(position);
        let readable = self.read_on(&member)?;
        let data_folder = member.device.data_directory.path();
        self.departed.push(Departed {
            name: member.name.clone(),
            keyring: copy_kept_keys(data_folder)?,
            readable,
            waiting_member: None,
        });
        Ok(member)
    }

    fn keep_waiting(&mut self, member: Member) {
        if let Some(departed) = self.departed.last_mut() {
            departed.waiting_member = Some(member);
        }
    }

    fn membership_command(&self, command: &str, member: &Member) -> Value {
        json!({
            "command": command,
            "workspace_id": self.prepared.workspace_id,
            "device_id": member.device_id,
        })
    }
}
