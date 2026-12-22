use std::sync::Arc;

use keyring_core::{CredentialStore, Entry, Error as KeychainError};
use zeroize::Zeroizing;

use super::IdentityStoreError;
use super::platform_keychain::{describe_keychain_error, open_platform_store};
use super::secret_slots::{SecretSlot, SecretSlots};

const IDENTITY_ACCOUNT_NAME: &str = "device-identity";
const PEER_SECRET_ACCOUNT_NAME: &str = "peer-secret";
const AGENT_CREDENTIAL_ACCOUNT_NAME: &str = "agent-credential";

#[derive(Debug)]
pub struct KeychainIdentityStore {
    service_name: String,
    credential_store: Arc<CredentialStore>,
}

impl KeychainIdentityStore {
    #[must_use]
    pub fn new(
        service_name: &str,
        credential_store: Arc<CredentialStore>,
    ) -> Self {
        Self {
            service_name: service_name.to_owned(),
            credential_store,
        }
    }

    pub fn open_platform(
        service_name: &str,
    ) -> Result<Self, IdentityStoreError> {
        let credential_store = open_platform_store()?;
        Ok(Self::new(service_name, credential_store))
    }

    fn open_entry(
        &self,
        slot: SecretSlot,
    ) -> Result<Entry, IdentityStoreError> {
        let account_name = name_account(slot);
        self.credential_store
            .build(&self.service_name, account_name, None)
            .map_err(|error| describe_keychain_error(&error))
    }
}

impl SecretSlots for KeychainIdentityStore {
    fn read_slot(
        &self,
        slot: SecretSlot,
    ) -> Result<Option<Zeroizing<Vec<u8>>>, IdentityStoreError> {
        let entry = self.open_entry(slot)?;
        match entry.get_secret() {
            Ok(secret_bytes) => Ok(Some(Zeroizing::new(secret_bytes))),
            Err(KeychainError::NoEntry) => Ok(None),
            Err(error) => Err(describe_keychain_error(&error)),
        }
    }

    fn write_slot(
        &self,
        slot: SecretSlot,
        secret: &[u8],
    ) -> Result<(), IdentityStoreError> {
        let entry = self.open_entry(slot)?;
        entry
            .set_secret(secret)
            .map_err(|error| describe_keychain_error(&error))
    }

    fn forget_slot(&self, slot: SecretSlot) -> Result<(), IdentityStoreError> {
        let entry = self.open_entry(slot)?;
        match entry.delete_credential() {
            Ok(()) | Err(KeychainError::NoEntry) => Ok(()),
            Err(error) => Err(describe_keychain_error(&error)),
        }
    }
}

const fn name_account(slot: SecretSlot) -> &'static str {
    match slot {
        SecretSlot::Identity => IDENTITY_ACCOUNT_NAME,
        SecretSlot::PeerSecret => PEER_SECRET_ACCOUNT_NAME,
        SecretSlot::AgentCredential => AGENT_CREDENTIAL_ACCOUNT_NAME,
    }
}
