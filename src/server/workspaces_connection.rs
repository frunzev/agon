use agon_shared::answering::{
    AuthenticatedDevice, RequestBodies, ServerDesk, ServerError, TrustedSender,
};
use agon_shared::changes::Change;
use agon_shared::encryption::RequestSignature;
use agon_shared::ids::{DeviceId, WorkspaceId};
use agon_shared::refusals::Refusal;
use agon_workspaces::{
    Member, WorkspaceAnswers, WorkspaceBook, WorkspaceServer, WorkspaceState,
};
use chrono::{DateTime, Utc};
use orchestration_core::device::{Device, DeviceRole};
use orchestration_core::skill::Skill;

use crate::authentication::find_trusted_device;
use crate::backup_requests::refuse_server_keeper;
use crate::server::Server;
use crate::shared_skills::share_skills;
use crate::stored_state::StoredState;
use crate::workspace_reactions::{
    has_running_task_in, remove_work_of_deleted_workspace,
};

const THE_DEVICE: &str = "the device";

fn show_member(device: &Device) -> Member<'_> {
    Member {
        id: &device.id,
        name: &device.name,
        is_client: device.role != DeviceRole::Runner,
        is_revoked: device.revoked,
        let_in_by: device.approved_by.as_ref(),
        workspaces: &device.workspaces,
    }
}

impl WorkspaceState for StoredState {
    fn workspace_book(&self) -> &WorkspaceBook {
        &self.workspace_book
    }

    fn workspace_book_mut(&mut self) -> &mut WorkspaceBook {
        &mut self.workspace_book
    }

    fn find_member(&self, device_id: &DeviceId) -> Option<Member<'_>> {
        self.devices.get(device_id).map(show_member)
    }

    fn list_members(&self) -> Vec<Member<'_>> {
        self.devices.values().map(show_member).collect()
    }

    fn let_in(
        &mut self,
        device_id: &DeviceId,
        workspace_id: WorkspaceId,
        membership_proof: &[u8],
    ) -> Result<(), Refusal> {
        let device = self
            .devices
            .get_mut(device_id)
            .ok_or(Refusal::NotFound(THE_DEVICE))?;
        if !device.workspaces.contains(&workspace_id) {
            device.workspaces.push(workspace_id);
        }
        let proof = membership_proof.to_vec();
        device.workspace_proofs.insert(workspace_id, proof);
        Ok(())
    }

    fn let_out(&mut self, device_id: &DeviceId, workspace_id: WorkspaceId) {
        if let Some(device) = self.devices.get_mut(device_id) {
            device.workspaces.retain(|kept| *kept != workspace_id);
            device.workspace_proofs.remove(&workspace_id);
        }
    }

    fn require_no_kept_backup(
        &self,
        device_id: &DeviceId,
    ) -> Result<(), Refusal> {
        refuse_server_keeper(self, device_id)
    }

    fn has_running_task(&self, workspace_id: WorkspaceId) -> bool {
        has_running_task_in(self, workspace_id)
    }

    fn hear_workspace_deleted(&mut self, workspace_id: WorkspaceId) {
        remove_work_of_deleted_workspace(self, workspace_id);
    }
}

impl WorkspaceAnswers for StoredState {
    type SharedSkills = Vec<Skill>;
    type DeviceView = Device;

    fn share_skills(
        &mut self,
        creator_id: &DeviceId,
        skills: &Vec<Skill>,
    ) -> Result<(), ServerError> {
        share_skills(self, creator_id, skills)
    }

    fn show_device(
        &self,
        device_id: &DeviceId,
    ) -> Result<Device, ServerError> {
        self.devices
            .get(device_id)
            .cloned()
            .ok_or(ServerError::NotFound(THE_DEVICE))
    }
}

impl ServerDesk for Server {
    type State = StoredState;

    fn now(&self) -> DateTime<Utc> {
        Self::now(self)
    }

    fn request_bodies(&self) -> &RequestBodies {
        Self::request_bodies(self)
    }

    fn find_trusted_sender(
        &self,
        sender: &DeviceId,
    ) -> Result<TrustedSender, ServerError> {
        let device = find_trusted_device(self, sender)?;
        Ok(TrustedSender {
            device: AuthenticatedDevice {
                is_client: device.role != DeviceRole::Runner,
                is_runner: device.role != DeviceRole::Client,
                device_id: device.id,
            },
            signing_public_key: device.signing_public_key,
        })
    }

    fn admit_request(
        &self,
        signature: &RequestSignature,
        now: DateTime<Utc>,
    ) -> Result<(), ServerError> {
        Self::admit_request(self, signature, now)
    }

    fn read<Output>(
        &self,
        reader: impl FnOnce(&StoredState) -> Result<Output, ServerError>,
    ) -> Result<Output, ServerError> {
        Self::read(self, reader)
    }

    fn apply<Outcome>(
        &self,
        acting_device: &DeviceId,
        change: impl FnOnce(
            &mut StoredState,
            DateTime<Utc>,
        ) -> Result<Change<Outcome>, ServerError>,
    ) -> Result<Outcome, ServerError> {
        Self::apply(self, acting_device, change)
    }
}

impl WorkspaceServer for Server {
    fn public_address(&self) -> &str {
        &self.settings().public_address
    }
}
