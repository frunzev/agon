use agon_shared::encryption::{device_id_for, verify_signature};
use agon_shared::ids::DeviceId;
use serde::{Deserialize, Serialize};

use super::account_requests::revocation_statement;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignedRevocation {
    pub device_id: DeviceId,
    pub revoked_by: DeviceId,
    pub approval_signature: Vec<u8>,
}

impl SignedRevocation {
    #[must_use]
    pub fn is_signed_with(&self, revoker_signing_key: &[u8]) -> bool {
        device_id_for(revoker_signing_key) == self.revoked_by
            && verify_signature(
                revoker_signing_key,
                &revocation_statement(&self.device_id),
                &self.approval_signature,
            )
            .is_ok()
    }
}
