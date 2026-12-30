use agon_modules::workspaces::{
    DeviceProblem, KeyTrust, SealedWorkspaceKey, TrustedSenders,
};
use agon_shared::ids::{DeviceId, WorkspaceId};
use orchestration_security::trust_record::TrustRecord;

use crate::device_trust::TrustedDevices;
use crate::node::Node;

#[derive(Debug)]
struct RecordedSenders(TrustRecord);

impl TrustedSenders for RecordedSenders {
    fn is_trusted_client(&self, device_id: &DeviceId) -> bool {
        self.0.is_trusted_client(device_id)
    }

    fn is_outdated_key(
        &self,
        workspace_id: WorkspaceId,
        generation: u64,
    ) -> bool {
        self.0.is_outdated_key(workspace_id, generation)
    }
}

impl KeyTrust for TrustedDevices {
    fn read_trusted_senders(
        &self,
    ) -> Result<impl TrustedSenders, DeviceProblem> {
        Ok(RecordedSenders(self.read()?))
    }

    fn remember_keys(
        &self,
        held_keys: &[SealedWorkspaceKey],
    ) -> Result<(), DeviceProblem> {
        Ok(self.change(|record| {
            for held in held_keys {
                record.remember_key(held.workspace_id, held.generation);
            }
            Ok(())
        })?)
    }
}

impl KeyTrust for Node {
    fn read_trusted_senders(
        &self,
    ) -> Result<impl TrustedSenders, DeviceProblem> {
        self.trusted_devices().read_trusted_senders()
    }

    fn remember_keys(
        &self,
        held_keys: &[SealedWorkspaceKey],
    ) -> Result<(), DeviceProblem> {
        self.trusted_devices().remember_keys(held_keys)
    }
}
