use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::identifiers::AttachedFileId;

pub const MAXIMUM_ATTACHED_FILE_BYTES: u64 = 10 * 1024 * 1024;
pub const ATTACHED_FILES_FOLDER: &str = ".agon-files";
const FILES_HEADING: &str = "Attached files:";
const NAME_OPENING: &str = "- ";
const REFERENCE_OPENING: &str = " (agon-file:";
const REFERENCE_END: &str = ")";
const REPLACEMENT_CHARACTER: char = '_';
const FORBIDDEN_CHARACTERS: [char; 9] =
    ['/', '\\', ':', '*', '?', '"', '<', '>', '|'];
const FOLDER_NAMES: [&str; 3] = ["", ".", ".."];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttachedFile {
    pub id: AttachedFileId,
    pub name: String,
}

#[must_use]
pub fn clean_file_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|character| {
            let is_forbidden = character.is_control()
                || FORBIDDEN_CHARACTERS.contains(&character);
            if is_forbidden {
                return REPLACEMENT_CHARACTER;
            }
            character
        })
        .collect();
    if FOLDER_NAMES.contains(&cleaned.as_str()) {
        return REPLACEMENT_CHARACTER.to_string();
    }
    cleaned
}

#[must_use]
pub fn write_attached_file(file: &AttachedFile) -> String {
    let AttachedFile { id, name } = file;
    let id = id.0;
    format!(
        "{FILES_HEADING}\n\
         {NAME_OPENING}{name}{REFERENCE_OPENING}{id}{REFERENCE_END}"
    )
}

#[must_use]
pub fn read_attached_file(message_line: &str) -> Option<AttachedFile> {
    let reference = message_line
        .strip_prefix(NAME_OPENING)?
        .strip_suffix(REFERENCE_END)?;
    let (name, id) = reference.rsplit_once(REFERENCE_OPENING)?;
    let id = AttachedFileId(Uuid::parse_str(id).ok()?);
    if clean_file_name(name) != name {
        return None;
    }
    Some(AttachedFile {
        id,
        name: name.to_owned(),
    })
}

#[must_use]
pub fn describe_placed_file(name: &str, place: &str) -> String {
    format!("{NAME_OPENING}{name} ({place})")
}

#[must_use]
pub fn shorten_placed_path(path_in_task: &str) -> &str {
    path_in_task
        .strip_prefix(ATTACHED_FILES_FOLDER)
        .and_then(|path| path.strip_prefix('/')?.split_once('/'))
        .map_or(path_in_task, |(_id, name)| name)
}
