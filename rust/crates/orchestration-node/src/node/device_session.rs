use std::sync::Arc;

use orchestration_api::accounts::AccountView;
use orchestration_core::device::Device;
use orchestration_security::identity::DeviceIdentity;

use crate::content_sealing::WorkspaceKeyring;
use crate::device_trust::{TrustedDevices, keep_proven_workspaces};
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

    pub async fn list_devices(&self) -> Result<Vec<Device>, NodeError> {
        let listed_devices = self.client().list_unproven_devices().await?;
        let proven_devices =
            self.trusted_devices.keep_proven(listed_devices)?;
        Ok(keep_proven_workspaces(&self.keyring, proven_devices))
    }
}
