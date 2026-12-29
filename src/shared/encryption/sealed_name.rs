use super::sealed_text::{SEALED_TEXT_PREFIX, open_text, seal_shared_text};
use super::security_error::SecurityError;
use super::workspace_key::WorkspaceKey;
use crate::ids::{is_device_id_text, split_device_part};

const SEALED_COPY_SEPARATOR: char = '.';

pub fn seal_name(
    workspace_keys: &[&WorkspaceKey],
    name: &str,
) -> Result<String, SecurityError> {
    let name_keys: Vec<WorkspaceKey> =
        workspace_keys.iter().map(|key| key.name_key()).collect();
    seal_shared_text(&name_keys.iter().collect::<Vec<_>>(), name)
}

pub fn open_name(
    workspace_key: &WorkspaceKey,
    sealed_name: &str,
) -> Result<String, SecurityError> {
    open_text(&workspace_key.name_key(), sealed_name)
}

pub fn seal_address(
    workspace_keys: &[&WorkspaceKey],
    address: &str,
) -> Result<String, SecurityError> {
    let (folder_owner, hidden_part) = split_hidden_part(address);
    let sealed_part = seal_name(workspace_keys, hidden_part)?;
    Ok(format!("{folder_owner}{sealed_part}"))
}

#[must_use]
pub fn split_hidden_part(address: &str) -> (&str, &str) {
    let hidden_part = split_device_part(address)
        .filter(|(folder_owner, _path)| is_device_id_text(folder_owner))
        .map_or(address, |(_folder_owner, path)| path);
    address.split_at(address.len() - hidden_part.len())
}

#[must_use]
pub fn is_sealed_name(name: &str) -> bool {
    let copies = name.strip_prefix(SEALED_TEXT_PREFIX).unwrap_or_default();
    !copies.is_empty() && copies.chars().all(is_sealed_character)
}

#[must_use]
pub fn is_sealed_address(address: &str) -> bool {
    is_sealed_name(split_hidden_part(address).1)
}

#[must_use]
pub fn split_at_sealed_name(text: &str) -> Option<(&str, &str, &str)> {
    let (before, sealed) = text.split_at(text.find(SEALED_TEXT_PREFIX)?);
    let copies = &sealed[SEALED_TEXT_PREFIX.len()..];
    let end = copies.find(|letter| !is_sealed_character(letter));
    let copies = &copies[..end.unwrap_or(copies.len())];
    let copies = copies.trim_end_matches(SEALED_COPY_SEPARATOR);
    let length = SEALED_TEXT_PREFIX.len() + copies.len();
    let (sealed_name, after) = sealed.split_at(length);
    Some((before, sealed_name, after))
}

const fn is_sealed_character(letter: char) -> bool {
    letter.is_ascii_hexdigit() || letter == SEALED_COPY_SEPARATOR
}
