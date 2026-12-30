use std::sync::Arc;

use agon_modules::workspaces::{
    WorkspaceKeyProblem, WorkspaceKeyring, has_outdated_key,
    keep_proven_workspaces,
};
use agon_shared::encryption::DeviceIdentity;
use orchestration_api::accounts::AccountView;
use orchestration_core::device::{Device, Runner};
use orchestration_core::workspace::Project;

use crate::content_sealing::{open_projects, open_runner};
use crate::device_trust::TrustedDevices;
use crate::node_error::NodeError;
use crate::server_client::{ServerClient, SignedServerClient};
use crate::workspaces_connection::describe_device;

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
            .map(describe_device);
        if own_listing.is_some_and(|own| has_outdated_key(&self.keyring, &own))
        {
            return Err(WorkspaceKeyProblem::Outdated.into());
        }
        self.prove_devices(listed_devices)
    }

    fn prove_devices(
        &self,
        listed_devices: Vec<Device>,
    ) -> Result<Vec<Device>, NodeError> {
        let mut proven_devices = Vec::new();
        for device in self.trusted_devices.keep_proven(listed_devices)? {
            let described = describe_device(&device);
            let proven = keep_proven_workspaces(&self.keyring, described);
            proven_devices.push(Device {
                workspaces: proven.workspaces,
                ..device
            });
        }
        Ok(proven_devices)
    }
}
