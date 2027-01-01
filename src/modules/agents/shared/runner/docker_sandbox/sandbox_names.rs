use std::path::Path;

use agon_shared::ids::generate_uuid;
use sha2::{Digest, Sha256};

const RUN_START: &str = "run";
const BUILDER_START: &str = "builder";
const NAME_SEPARATOR: char = '.';
const FOLDER_KEY_BYTES: usize = 8;

#[must_use]
pub fn name_run_sandbox(task_folder: &Path) -> String {
    let start = describe_run_start(task_folder);
    format!("{start}{}", generate_uuid().simple())
}

#[must_use]
pub fn name_builder_sandbox() -> String {
    let identifier = generate_uuid().simple();
    format!("{BUILDER_START}{NAME_SEPARATOR}{identifier}")
}

#[must_use]
pub fn is_run_sandbox(name: &str) -> bool {
    starts_with_part(name, RUN_START)
}

#[must_use]
pub fn is_builder_sandbox(name: &str) -> bool {
    starts_with_part(name, BUILDER_START)
}

#[must_use]
pub fn works_in_folder(name: &str, task_folder: &Path) -> bool {
    name.starts_with(&describe_run_start(task_folder))
}

fn describe_run_start(task_folder: &Path) -> String {
    let folder_name = task_folder.file_name().unwrap_or_default();
    let digest = Sha256::digest(folder_name.as_encoded_bytes());
    let folder_key = hex::encode(&digest[..FOLDER_KEY_BYTES]);
    format!("{RUN_START}{NAME_SEPARATOR}{folder_key}{NAME_SEPARATOR}")
}

fn starts_with_part(name: &str, part: &str) -> bool {
    name.split_once(NAME_SEPARATOR)
        .is_some_and(|(start, _rest)| start == part)
}
