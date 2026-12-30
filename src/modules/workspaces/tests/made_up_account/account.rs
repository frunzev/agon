use std::collections::{BTreeMap, BTreeSet};

use agon_modules::workspaces::{
    Member, WorkspaceAnswers, WorkspaceBook, WorkspaceState,
};
use agon_shared::answering::ServerError;
use agon_shared::ids::{DeviceId, WorkspaceId};
use agon_shared::refusals::Refusal;
use serde::{Deserialize, Serialize};

pub const KEEPS_A_BACKUP: &str = "this device keeps a backup";
pub const FOREIGN_SKILL: &str = "that skill is not yours";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MadeUpDevice {
    pub id: DeviceId,
    pub name: String,
    pub signing_public_key: Vec<u8>,
    pub is_client: bool,
    pub is_runner: bool,
    pub is_revoked: bool,
    pub let_in_by: Option<DeviceId>,
    pub workspaces: Vec<WorkspaceId>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MadeUpSkill {
    pub text: String,
    pub only_in: Option<WorkspaceId>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Account {
    pub book: WorkspaceBook,
    pub devices: BTreeMap<DeviceId, MadeUpDevice>,
    pub backup_keepers: BTreeSet<DeviceId>,
    pub busy_workspaces: BTreeSet<WorkspaceId>,
    pub heard_deletions: Vec<WorkspaceId>,
    pub shared_skills: Vec<MadeUpSkill>,
}

impl Account {
    pub fn is_in(
        &self,
        device_id: &DeviceId,
        workspace_id: WorkspaceId,
    ) -> bool {
        let device = self.devices.get(device_id);
        device.is_some_and(|device| device.workspaces.contains(&workspace_id))
    }

    pub fn opens(
        &self,
        device_id: &DeviceId,
        workspace_id: WorkspaceId,
    ) -> bool {
        self.is_in(device_id, workspace_id)
            && self
                .devices
                .get(device_id)
                .is_some_and(|device| device.is_client && !device.is_revoked)
    }

    pub fn reaches(&self, device_id: &DeviceId, skill: &MadeUpSkill) -> bool {
        self.book.list().any(|workspace| {
            skill.only_in.is_none_or(|place| place == workspace.id)
                && self.is_in(device_id, workspace.id)
        })
    }

    pub fn list_ids(&self) -> Vec<WorkspaceId> {
        self.book.list().map(|workspace| workspace.id).collect()
    }
}

fn show(device: &MadeUpDevice) -> Member<'_> {
    Member {
        id: &device.id,
        name: &device.name,
        is_client: device.is_client,
        is_revoked: device.is_revoked,
        let_in_by: device.let_in_by.as_ref(),
        workspaces: &device.workspaces,
    }
}

impl WorkspaceState for Account {
    fn workspace_book(&self) -> &WorkspaceBook {
        &self.book
    }

    fn workspace_book_mut(&mut self) -> &mut WorkspaceBook {
        &mut self.book
    }

    fn find_member(&self, device_id: &DeviceId) -> Option<Member<'_>> {
        self.devices.get(device_id).map(show)
    }

    fn list_members(&self) -> Vec<Member<'_>> {
        self.devices.values().map(show).collect()
    }

    fn let_in(
        &mut self,
        device_id: &DeviceId,
        workspace_id: WorkspaceId,
        _membership_proof: &[u8],
    ) -> Result<(), Refusal> {
        let device = self
            .devices
            .get_mut(device_id)
            .ok_or(Refusal::NotFound("the device"))?;
        if !device.workspaces.contains(&workspace_id) {
            device.workspaces.push(workspace_id);
        }
        Ok(())
    }

    fn let_out(&mut self, device_id: &DeviceId, workspace_id: WorkspaceId) {
        if let Some(device) = self.devices.get_mut(device_id) {
            device.workspaces.retain(|kept| *kept != workspace_id);
        }
    }

    fn require_no_kept_backup(
        &self,
        device_id: &DeviceId,
    ) -> Result<(), Refusal> {
        if self.backup_keepers.contains(device_id) {
            return Err(Refusal::Conflict(KEEPS_A_BACKUP.to_owned()));
        }
        Ok(())
    }

    fn has_running_task(&self, workspace_id: WorkspaceId) -> bool {
        self.busy_workspaces.contains(&workspace_id)
    }

    fn hear_workspace_deleted(&mut self, workspace_id: WorkspaceId) {
        self.heard_deletions.push(workspace_id);
    }
}

impl WorkspaceAnswers for Account {
    type SharedSkills = Vec<MadeUpSkill>;
    type DeviceView = DeviceId;

    fn share_skills(
        &mut self,
        creator_id: &DeviceId,
        skills: &Vec<MadeUpSkill>,
    ) -> Result<(), ServerError> {
        if !skills.iter().all(|skill| self.reaches(creator_id, skill)) {
            return Err(ServerError::Forbidden(FOREIGN_SKILL));
        }
        self.shared_skills.extend_from_slice(skills);
        Ok(())
    }

    fn show_device(
        &self,
        device_id: &DeviceId,
    ) -> Result<DeviceId, ServerError> {
        Ok(device_id.clone())
    }
}
