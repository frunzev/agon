use std::collections::BTreeSet;
use std::sync::Arc;

use orchestration_api::accounts::AccountView;
use orchestration_core::device::{Device, Runner};
use orchestration_core::identifiers::WorkspaceId;
use orchestration_core::workspace::Project;
use orchestration_security::identity::DeviceIdentity;

use crate::content_sealing::{
    WorkspaceKeyProblem, WorkspaceKeyring, open_projects, open_runner,
};
use crate::device_trust::{
    TrustedDevices, is_proven_member, keep_proven_workspaces,
};
use crate::node_error::NodeError;
use crate::server_client::{ServerClient, SignedServerClient};

#[derive(Debug)]
pub struct DeviceSession {
    pub identity: Arc<DeviceIdentity>,
    pub account: AccountView,
    pub keyring: WorkspaceKeyring,
    pub trusted_devices: Arc<TrustedDevices>,
    pub server: ServerClient,
}

impl DeviceSession {
    #[must_use]
    pub fn client(&self) -> SignedServerClient<'_> {
        self.server.signed(&self.identity)
    }

    pub async fn list_projects(&self) -> Result<Vec<Project>, NodeError> {
        let stored_projects = self.client().list_projects().await?;
        Ok(open_projects(&self.keyring, &stored_projects))
    }

    pub async fn list_runners(&self) -> Result<Vec<Runner>, NodeError> {
        let stored_runners = self.client().list_runners().await?.into_iter();
        Ok(stored_runners
            .map(|runner| open_runner(&self.keyring, runner))
            .collect())
    }

    pub async fn list_devices(&self) -> Result<Vec<Device>, NodeError> {
        let listed_devices = self.client().list_unproven_devices().await?;
        let own_device_id = self.identity.device_id();
        let own_listing = listed_devices
            .iter()
            .find(|device| device.id == own_device_id)
            .cloned();
        if own_listing.is_some_and(|own| self.has_outdated_key(&own)) {
            return Err(WorkspaceKeyProblem::Outdated.into());
        }
        self.prove_devices(listed_devices)
    }

    pub(crate) fn prove_devices(
        &self,
        listed_devices: Vec<Device>,
    ) -> Result<Vec<Device>, NodeError> {
        let proven_devices =
            self.trusted_devices.keep_proven(listed_devices)?;
        Ok(keep_proven_workspaces(&self.keyring, proven_devices))
    }

    fn has_outdated_key(&self, own_listing: &Device) -> bool {
        let held: BTreeSet<WorkspaceId> =
            self.keyring.workspace_ids().collect();
        let listed = own_listing.workspaces.iter();
        listed
            .filter(|workspace_id| held.contains(workspace_id))
            .any(|workspace_id| {
                !is_proven_member(&self.keyring, own_listing, *workspace_id)
            })
    }
}
