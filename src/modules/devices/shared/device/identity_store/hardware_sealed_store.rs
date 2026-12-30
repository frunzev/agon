use std::path::PathBuf;
use std::sync::Arc;

use zeroize::Zeroizing;

use super::IdentityStoreError;
use super::encrypted_file_identity_store::EncryptedFileIdentityStore;
use super::secret_files::{read_secret_file, write_secret_file};
use super::secret_slots::{SecretSlot, SecretSlots};
use super::secure_hardware::{STORE_KEY_LENGTH, SecureHardware};

#[derive(Clone, Debug)]
pub struct HardwareSealedStore {
    hardware: Arc<dyn SecureHardware>,
    key_handle_path: PathBuf,
    sealed_identity_path: PathBuf,
}

impl HardwareSealedStore {
    #[must_use]
    pub fn new(
        hardware: Arc<dyn SecureHardware>,
        key_handle_path: PathBuf,
        sealed_identity_path: PathBuf,
    ) -> Self {
        Self {
            hardware,
            key_handle_path,
            sealed_identity_path,
        }
    }

    fn open_sealed_files(
        &self,
        key_handle: &[u8],
    ) -> Result<EncryptedFileIdentityStore, IdentityStoreError> {
        let store_key = self.derive_store_key(key_handle)?;
        let identity_path = self.sealed_identity_path.clone();
        EncryptedFileIdentityStore::new(identity_path, store_key.as_slice())
    }

    fn derive_store_key(
        &self,
        key_handle: &[u8],
    ) -> Result<Zeroizing<[u8; STORE_KEY_LENGTH]>, IdentityStoreError> {
        if let Ok(store_key) = self.hardware.derive_store_key(key_handle) {
            return Ok(store_key);
        }
        let fresh_key_handle = self.hardware.make_key()?;
        self.hardware.derive_store_key(&fresh_key_handle)?;
        self.hardware
            .derive_store_key(key_handle)
            .map_err(|_| IdentityStoreError::WrongStoreKey)
    }

    fn read_or_make_key_handle(
        &self,
    ) -> Result<Zeroizing<Vec<u8>>, IdentityStoreError> {
        if let Some(key_handle) = read_secret_file(&self.key_handle_path)? {
            return Ok(key_handle);
        }
        let key_handle = Zeroizing::new(self.hardware.make_key()?);
        write_secret_file(&self.key_handle_path, &key_handle)?;
        Ok(key_handle)
    }
}

impl SecretSlots for HardwareSealedStore {
    fn read_slot(
        &self,
        slot: SecretSlot,
    ) -> Result<Option<Zeroizing<Vec<u8>>>, IdentityStoreError> {
        let Some(key_handle) = read_secret_file(&self.key_handle_path)? else {
            return Ok(None);
        };
        self.open_sealed_files(&key_handle)?.read_slot(slot)
    }

    fn write_slot(
        &self,
        slot: SecretSlot,
        secret: &[u8],
    ) -> Result<(), IdentityStoreError> {
        let key_handle = self.read_or_make_key_handle()?;
        self.open_sealed_files(&key_handle)?
            .write_slot(slot, secret)
    }

    fn forget_slot(&self, slot: SecretSlot) -> Result<(), IdentityStoreError> {
        let Some(key_handle) = read_secret_file(&self.key_handle_path)? else {
            return Ok(());
        };
        self.open_sealed_files(&key_handle)?.forget_slot(slot)
    }
}
