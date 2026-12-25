use orchestration_core::device::HardwareKeyKind;
use orchestration_secure_enclave::{
    SecureEnclaveError, derive_store_key, make_enclave_key,
};
use zeroize::Zeroizing;

use super::IdentityStoreError;
use super::secure_hardware::{STORE_KEY_LENGTH, SecureHardware};

#[derive(Debug)]
pub(super) struct AppleSecureEnclave;

impl From<SecureEnclaveError> for IdentityStoreError {
    fn from(problem: SecureEnclaveError) -> Self {
        Self::SecureHardware(problem.to_string())
    }
}

impl SecureHardware for AppleSecureEnclave {
    fn key_kind(&self) -> HardwareKeyKind {
        HardwareKeyKind::SecureEnclave
    }

    fn make_key(&self) -> Result<Vec<u8>, IdentityStoreError> {
        Ok(make_enclave_key()?)
    }

    fn derive_store_key(
        &self,
        key_handle: &[u8],
    ) -> Result<Zeroizing<[u8; STORE_KEY_LENGTH]>, IdentityStoreError> {
        Ok(derive_store_key(key_handle)?)
    }
}
