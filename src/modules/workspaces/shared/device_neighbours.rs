use std::collections::BTreeMap;

use agon_shared::encryption::DeviceIdentity;
use agon_shared::ids::{DeviceId, WorkspaceId};

use super::device_keyring::WorkspaceKeyring;
use super::device_problem::DeviceProblem;
use super::device_requests::ServerRequest;
use super::sealed_workspace_key::SealedWorkspaceKey;
use super::workspace::Workspace;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkspaceDevice {
    pub id: DeviceId,
    pub sealing_public_key: Vec<u8>,
    pub is_client: bool,
    pub is_runner: bool,
    pub is_revoked: bool,
    pub workspaces: Vec<WorkspaceId>,
    pub workspace_proofs: BTreeMap<WorkspaceId, Vec<u8>>,
}

impl WorkspaceDevice {
    #[must_use]
    pub fn is_member(&self, workspace_id: WorkspaceId) -> bool {
        !self.is_revoked && self.workspaces.contains(&workspace_id)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountWorkspaces {
    pub device: WorkspaceDevice,
    pub workspaces: Vec<Workspace>,
    pub sealed_keys: Vec<SealedWorkspaceKey>,
    pub needing_new_key: Vec<WorkspaceId>,
}

pub trait AccountServer {
    fn ask(
        &self,
        request: ServerRequest,
    ) -> impl Future<Output = Result<Vec<u8>, DeviceProblem>> + Send;
}

pub trait AccountDevices {
    type Device: Clone + Send + Sync;

    fn list_devices(
        &self,
    ) -> impl Future<Output = Result<Vec<Self::Device>, DeviceProblem>> + Send;

    fn keep_proven(
        &self,
        listed: Vec<Self::Device>,
    ) -> Result<Vec<Self::Device>, DeviceProblem>;

    fn describe(&self, device: &Self::Device) -> WorkspaceDevice;
}

pub trait OwnKeys {
    fn identity(&self) -> &DeviceIdentity;

    fn keyring(&self) -> &WorkspaceKeyring;
}

pub trait WorkspaceSession:
    AccountServer + AccountDevices + OwnKeys + Send + Sync
{
}

impl<Session> WorkspaceSession for Session where
    Session: AccountServer + AccountDevices + OwnKeys + Send + Sync
{
}

pub trait KeySafe {
    fn load_workspaces(&self) -> Result<AccountWorkspaces, DeviceProblem>;

    fn save_workspaces(
        &self,
        workspaces: &AccountWorkspaces,
    ) -> Result<(), DeviceProblem>;
}

pub trait TrustedSenders {
    fn is_trusted_client(&self, device_id: &DeviceId) -> bool;

    fn is_outdated_key(
        &self,
        workspace_id: WorkspaceId,
        generation: u64,
    ) -> bool;
}

pub trait KeyTrust {
    fn read_trusted_senders(
        &self,
    ) -> Result<impl TrustedSenders, DeviceProblem>;

    fn remember_keys(
        &self,
        held_keys: &[SealedWorkspaceKey],
    ) -> Result<(), DeviceProblem>;
}

pub trait AccountUpdates {
    type Session: WorkspaceSession;

    fn open_session(&self) -> Result<Self::Session, DeviceProblem>;

    fn pause_updates(&self) -> impl Future<Output = impl Send> + Send;

    fn take_over_account(
        &self,
        session: &Self::Session,
    ) -> impl Future<Output = Result<AccountWorkspaces, DeviceProblem>> + Send;

    fn refresh_account(
        &self,
        session: &Self::Session,
    ) -> impl Future<Output = Result<AccountWorkspaces, DeviceProblem>> + Send;

    fn report_unchanged_key(&self, problem: &DeviceProblem);
}
