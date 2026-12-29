use orchestration_api::accounts::{AccountView, SealedWorkspaceKey};
use orchestration_core::approval::ApprovalPolicy;
use orchestration_core::device::{Device, DeviceRole};
use orchestration_core::identifiers::WorkspaceId;
use orchestration_core::protected_files::ProtectedFiles;
use orchestration_core::workspace::Workspace;
use orchestration_node::content_sealing::{KeyRecipient, hand_over_key};
use orchestration_node::device_trust::TrustedDevices;
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::sealing::WorkspaceKeyChain;
use proptest::prelude::*;
use tempfile::TempDir;

use crate::support::granted_devices::{
    begin_record, describe_device, granted_after, let_in,
};
use crate::support::test_device::fail;

const RECORD_NAME: &str = "trusted-devices.json";
const HANDED_OVER_AT: i64 = 2;

pub struct JoinedDevice {
    _folder: TempDir,
    pub trusted_devices: TrustedDevices,
    pub founder: DeviceIdentity,
    pub identity: DeviceIdentity,
    pub device: Device,
}

impl JoinedDevice {
    pub fn join(role: DeviceRole) -> Result<Self, TestCaseError> {
        let folder = TempDir::new().map_err(fail)?;
        let trusted_devices =
            TrustedDevices::kept_in(folder.path().join(RECORD_NAME));
        let founder = DeviceIdentity::generate().map_err(fail)?;
        trusted_devices
            .save(&begin_record(&founder)?)
            .map_err(fail)?;
        let identity = DeviceIdentity::generate().map_err(fail)?;
        let device = describe_device(&identity, role);
        Ok(Self {
            _folder: folder,
            trusted_devices,
            device: let_in(device, &founder, granted_after(1)),
            founder,
            identity,
        })
    }

    pub fn admit(
        &self,
        role: DeviceRole,
    ) -> Result<(DeviceIdentity, Device), TestCaseError> {
        let identity = DeviceIdentity::generate().map_err(fail)?;
        let device = let_in(
            describe_device(&identity, role),
            &self.founder,
            granted_after(HANDED_OVER_AT),
        );
        self.trusted_devices
            .keep_proven(vec![device.clone()])
            .map_err(fail)?;
        Ok((identity, device))
    }

    pub fn account_with(&self, keys: &[SealedWorkspaceKey]) -> AccountView {
        let mut device = self.device.clone();
        let mut workspaces = Vec::new();
        for key in keys {
            device.workspaces.push(key.workspace_id);
            let proof = key.membership_proof.clone();
            device.workspace_proofs.insert(key.workspace_id, proof);
            workspaces.push(describe_workspace(key.workspace_id));
        }
        AccountView {
            device,
            workspaces,
            sealed_workspace_keys: keys.to_vec(),
            workspaces_needing_new_key: Vec::new(),
        }
    }
}

pub fn hand_new_key(
    sender: &DeviceIdentity,
    recipient: &DeviceIdentity,
    workspace_id: WorkspaceId,
) -> Result<SealedWorkspaceKey, TestCaseError> {
    let first_key = WorkspaceKeyChain::begin().map_err(fail)?;
    hand_chain(sender, recipient, workspace_id, &first_key)
}

pub fn hand_chain(
    sender: &DeviceIdentity,
    recipient: &DeviceIdentity,
    workspace_id: WorkspaceId,
    chain: &WorkspaceKeyChain,
) -> Result<SealedWorkspaceKey, TestCaseError> {
    let public = recipient.public_identity();
    let recipient = KeyRecipient::from(&public);
    hand_over_key(sender, recipient, workspace_id, chain).map_err(fail)
}

fn describe_workspace(id: WorkspaceId) -> Workspace {
    Workspace {
        id,
        name: "work".to_owned(),
        app_server_address: String::new(),
        approval_policy: ApprovalPolicy::default(),
        protected_files: ProtectedFiles::default(),
    }
}
