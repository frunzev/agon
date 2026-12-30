use std::path::PathBuf;

use zeroize::Zeroizing;

use super::IdentityStoreError;
use super::secret_file_paths::SecretFilePaths;
use super::secret_files::{
    read_secret_file, remove_secret_file, write_secret_file,
};
use super::secret_slots::{SecretSlot, SecretSlots};

const PEER_SECRET_FILE_NAME: &str = "peer-secret.key";
const AGENT_CREDENTIAL_FILE_NAME: &str = "agent-credential.key";

#[derive(Debug)]
pub struct FileIdentityStore {
    paths: SecretFilePaths,
}

impl FileIdentityStore {
    #[must_use]
    pub fn new(identity_path: PathBuf) -> Self {
        let paths = SecretFilePaths::beside_identity(
            identity_path,
            PEER_SECRET_FILE_NAME,
            AGENT_CREDENTIAL_FILE_NAME,
        );
        Self { paths }
    }
}

impl SecretSlots for FileIdentityStore {
    fn read_slot(
        &self,
        slot: SecretSlot,
    ) -> Result<Option<Zeroizing<Vec<u8>>>, IdentityStoreError> {
        read_secret_file(self.paths.path_of(slot))
    }

    fn write_slot(
        &self,
        slot: SecretSlot,
        secret: &[u8],
    ) -> Result<(), IdentityStoreError> {
        write_secret_file(self.paths.path_of(slot), secret)
    }

    fn forget_slot(&self, slot: SecretSlot) -> Result<(), IdentityStoreError> {
        remove_secret_file(self.paths.path_of(slot))
    }
}
