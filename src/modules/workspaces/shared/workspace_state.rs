use agon_shared::answering::{ServerDesk, ServerError};
use agon_shared::ids::{DeviceId, WorkspaceId};
use serde::Serialize;
use serde::de::DeserializeOwned;

use super::workspace::Workspace;
use super::workspace_book::WorkspaceBook;

#[derive(Clone, Copy, Debug)]
pub struct Member<'state> {
    pub id: &'state DeviceId,
    pub name: &'state str,
    pub is_client: bool,
    pub is_revoked: bool,
    pub let_in_by: Option<&'state DeviceId>,
    pub workspaces: &'state [WorkspaceId],
}

impl Member<'_> {
    #[must_use]
    pub fn is_in(&self, workspace_id: WorkspaceId) -> bool {
        self.workspaces.contains(&workspace_id)
    }

    #[must_use]
    pub fn opens(&self, workspace_id: WorkspaceId) -> bool {
        self.is_client && !self.is_revoked && self.is_in(workspace_id)
    }
}

pub trait WorkspaceState {
    fn workspace_book(&self) -> &WorkspaceBook;

    fn workspace_book_mut(&mut self) -> &mut WorkspaceBook;

    fn find_member(&self, device_id: &DeviceId) -> Option<Member<'_>>;

    fn list_members(&self) -> Vec<Member<'_>>;

    fn let_in(
        &mut self,
        device_id: &DeviceId,
        workspace_id: WorkspaceId,
        membership_proof: &[u8],
    ) -> Result<(), ServerError>;

    fn let_out(&mut self, device_id: &DeviceId, workspace_id: WorkspaceId);
}

pub trait WorkspaceNeighbours: WorkspaceState {
    type SharedSkills: Default + DeserializeOwned;
    type DeviceView: Serialize;

    fn share_skills(
        &mut self,
        creator_id: &DeviceId,
        skills: &Self::SharedSkills,
    ) -> Result<(), ServerError>;

    fn refuse_server_keeper(
        &self,
        device_id: &DeviceId,
    ) -> Result<(), ServerError>;

    fn show_device(
        &self,
        device_id: &DeviceId,
    ) -> Result<Self::DeviceView, ServerError>;

    fn remove_work_in(
        &mut self,
        workspace: &Workspace,
    ) -> Result<(), ServerError>;

    fn remove_what_no_workspace_sees(&mut self);
}

pub trait WorkspaceServer: ServerDesk<State: WorkspaceNeighbours> {
    fn public_address(&self) -> &str;
}
