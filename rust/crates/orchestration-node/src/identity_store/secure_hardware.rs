use std::fmt::Debug;
use std::sync::Arc;

use orchestration_core::device::HardwareKeyKind;
use zeroize::Zeroizing;

use super::IdentityStoreError;

pub const STORE_KEY_LENGTH: usize = 32;

pub trait SecureHardware: Send + Sync + Debug {
    fn key_kind(&self) -> HardwareKeyKind;

    fn make_key(&self) -> Result<Vec<u8>, IdentityStoreError>;

    fn derive_store_key(
        &self,
        key_handle: &[u8],
    ) -> Result<Zeroizing<[u8; STORE_KEY_LENGTH]>, IdentityStoreError>;
}

#[cfg(target_os = "macos")]
#[must_use]
pub fn detect_secure_hardware() -> Option<Arc<dyn SecureHardware>> {
    if !orchestration_secure_enclave::is_secure_enclave_available() {
        return None;
    }
    Some(Arc::new(super::apple_secure_enclave::AppleSecureEnclave))
}

#[cfg(not(target_os = "macos"))]
#[must_use]
pub fn detect_secure_hardware() -> Option<Arc<dyn SecureHardware>> {
    None
}
