use orchestration_core::identifiers::AttachedFileId;
use sha2::{Digest, Sha256};
use uuid::{Builder, Version};

use crate::error::SecurityError;

const IDENTIFIER_LENGTH: usize = 16;

#[must_use]
pub fn derive_attached_file_id(sealed_contents: &[u8]) -> AttachedFileId {
    let digest = Sha256::digest(sealed_contents);
    let mut identifier_bytes = [0; IDENTIFIER_LENGTH];
    identifier_bytes.copy_from_slice(&digest[..IDENTIFIER_LENGTH]);
    AttachedFileId(Builder::from_custom_bytes(identifier_bytes).into_uuid())
}

pub fn check_attached_file(
    file_id: AttachedFileId,
    sealed_contents: &[u8],
) -> Result<(), SecurityError> {
    let names_contents = file_id.0.get_version() == Some(Version::Custom);
    if names_contents && file_id != derive_attached_file_id(sealed_contents) {
        return Err(SecurityError::AttachedFileMismatch);
    }
    Ok(())
}
