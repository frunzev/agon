use std::path::PathBuf;

use orchestration_security::sealing::WorkspaceKey;
use zeroize::Zeroizing;

use super::IdentityStoreError;
use super::secret_file_paths::SecretFilePaths;
use super::secret_files::{
    read_secret_file, remove_secret_file, write_secret_file,
};
use super::secret_slots::{SecretSlot, SecretSlots};

const PEER_SECRET_FILE_NAME: &str = "peer-secret.sealed";
const AGENT_CREDENTIAL_FILE_NAME: &str = "agent-credential.sealed";

#[derive(Debug)]
pub struct EncryptedFileIdentityStore {
    paths: SecretFilePaths,
    file_key: WorkspaceKey,
}

impl EncryptedFileIdentityStore {
    pub fn new(
        identity_path: PathBuf,
        key_bytes: &[u8],
    ) -> Result<Self, IdentityStoreError> {
        let file_key = WorkspaceKey::from_bytes(key_bytes)
            .map_err(|_| IdentityStoreError::InvalidStoreKey)?;
        let paths = SecretFilePaths::beside_identity(
            identity_path,
            PEER_SECRET_FILE_NAME,
            AGENT_CREDENTIAL_FILE_NAME,
        );
        Ok(Self { paths, file_key })
    }
}

impl SecretSlots for EncryptedFileIdentityStore {
    fn read_slot(
        &self,
        slot: SecretSlot,
    ) -> Result<Option<Zeroizing<Vec<u8>>>, IdentityStoreError> {
        let Some(sealed_bytes) = read_secret_file(self.paths.path_of(slot))?
        else {
            return Ok(None);
        };
        let secret_bytes = self
            .file_key
            .decrypt(&sealed_bytes)
            .map_err(|_| IdentityStoreError::WrongStoreKey)?;
        Ok(Some(Zeroizing::new(secret_bytes)))
    }

    fn write_slot(
        &self,
        slot: SecretSlot,
        secret: &[u8],
    ) -> Result<(), IdentityStoreError> {
        let sealed_bytes = self
            .file_key
            .encrypt(secret)
            .map_err(|_| IdentityStoreError::SealingFailed)?;
        write_secret_file(self.paths.path_of(slot), &sealed_bytes)
    }

    fn forget_slot(&self, slot: SecretSlot) -> Result<(), IdentityStoreError> {
        remove_secret_file(self.paths.path_of(slot))
    }
}
