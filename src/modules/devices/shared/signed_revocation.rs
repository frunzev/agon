use std::collections::BTreeSet;

use agon_shared::encryption::{device_id_for, verify_signature};
use agon_shared::ids::DeviceId;
use serde::{Deserialize, Serialize};

use super::account_requests::{
    keeping_revocation_statement, revocation_statement,
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignedRevocation {
    pub device_id: DeviceId,
    pub revoked_by: DeviceId,
    pub approval_signature: Vec<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kept_devices: Option<BTreeSet<DeviceId>>,
}

impl SignedRevocation {
    #[must_use]
    pub fn is_signed_with(&self, revoker_signing_key: &[u8]) -> bool {
        let statement = match &self.kept_devices {
            Some(kept_devices) => {
                keeping_revocation_statement(&self.device_id, kept_devices)
            }
            None => revocation_statement(&self.device_id),
        };
        device_id_for(revoker_signing_key) == self.revoked_by
            && verify_signature(
                revoker_signing_key,
                &statement,
                &self.approval_signature,
            )
            .is_ok()
    }
}
