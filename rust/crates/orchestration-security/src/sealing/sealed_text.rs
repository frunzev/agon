use crate::error::SecurityError;
use crate::sealing::workspace_key::WorkspaceKey;

pub const SEALED_TEXT_PREFIX: &str = "sealed-v1:";
const SEALED_COPY_SEPARATOR: &str = ".";

pub fn seal_text(
    workspace_key: &WorkspaceKey,
    text: &str,
) -> Result<String, SecurityError> {
    seal_shared_text(&[workspace_key], text)
}

pub fn seal_shared_text(
    workspace_keys: &[&WorkspaceKey],
    text: &str,
) -> Result<String, SecurityError> {
    let mut sealed_copies = Vec::new();
    for workspace_key in workspace_keys {
        let encrypted = workspace_key.encrypt(text.as_bytes())?;
        sealed_copies.push(hex::encode(encrypted));
    }
    let joined_copies = sealed_copies.join(SEALED_COPY_SEPARATOR);
    Ok(format!("{SEALED_TEXT_PREFIX}{joined_copies}"))
}

pub fn share_sealed_text(
    workspace_key: &WorkspaceKey,
    sealed_text: &str,
    text: &str,
) -> Result<String, SecurityError> {
    let sealed_copy = hex::encode(workspace_key.encrypt(text.as_bytes())?);
    Ok(format!("{sealed_text}{SEALED_COPY_SEPARATOR}{sealed_copy}"))
}

#[must_use]
pub fn only_adds_copies(sealed_text: &str, shared_text: &str) -> bool {
    shared_text
        .strip_prefix(sealed_text)
        .is_some_and(|added| added.starts_with(SEALED_COPY_SEPARATOR))
}

pub fn open_text(
    workspace_key: &WorkspaceKey,
    sealed_text: &str,
) -> Result<String, SecurityError> {
    let joined_copies = sealed_text
        .strip_prefix(SEALED_TEXT_PREFIX)
        .ok_or(SecurityError::MalformedSealedText)?;

    let mut opening = Err(SecurityError::MalformedSealedText);
    for sealed_copy in joined_copies.split(SEALED_COPY_SEPARATOR) {
        opening = open_sealed_copy(workspace_key, sealed_copy);
        if opening.is_ok() {
            break;
        }
    }
    opening
}

fn open_sealed_copy(
    workspace_key: &WorkspaceKey,
    sealed_copy: &str,
) -> Result<String, SecurityError> {
    let encrypted = hex::decode(sealed_copy)
        .map_err(|_| SecurityError::MalformedSealedText)?;

    let plaintext = workspace_key.decrypt(&encrypted)?;

    String::from_utf8(plaintext)
        .map_err(|_| SecurityError::MalformedSealedText)
}
