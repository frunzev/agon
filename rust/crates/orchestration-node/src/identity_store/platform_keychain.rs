use std::sync::Arc;

use keyring_core::{CredentialStore, Error as KeychainError};

use super::IdentityStoreError;

impl From<KeychainError> for IdentityStoreError {
    fn from(problem: KeychainError) -> Self {
        Self::Keychain(problem.to_string())
    }
}

#[cfg(target_os = "macos")]
pub(super) fn build_platform_store()
-> Result<Arc<CredentialStore>, KeychainError> {
    let store: Arc<CredentialStore> =
        apple_native_keyring_store::keychain::Store::new()?;
    Ok(store)
}

#[cfg(target_os = "ios")]
pub(super) fn build_platform_store()
-> Result<Arc<CredentialStore>, KeychainError> {
    let store: Arc<CredentialStore> =
        apple_native_keyring_store::protected::Store::new()?;
    Ok(store)
}

#[cfg(target_os = "windows")]
pub(super) fn build_platform_store()
-> Result<Arc<CredentialStore>, KeychainError> {
    let store: Arc<CredentialStore> =
        windows_native_keyring_store::Store::new()?;
    Ok(store)
}

#[cfg(target_os = "linux")]
pub(super) fn build_platform_store()
-> Result<Arc<CredentialStore>, KeychainError> {
    let store: Arc<CredentialStore> =
        zbus_secret_service_keyring_store::Store::new()?;
    Ok(store)
}

#[cfg(not(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "windows",
    target_os = "linux"
)))]
pub(super) fn build_platform_store()
-> Result<Arc<CredentialStore>, KeychainError> {
    Err(KeychainError::NotSupportedByStore(
        "this platform has no keychain; use the encrypted_file store".into(),
    ))
}
