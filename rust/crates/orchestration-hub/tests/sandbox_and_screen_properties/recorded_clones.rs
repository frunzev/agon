use std::fs;
use std::path::{Path, PathBuf};

use orchestration_hub::cached_clones::{
    cached_clone_folder, encode_clone_folder_name, list_cached_repositories,
    record_clone_address,
};
use proptest::test_runner::TestCaseError;

use crate::process_and_cover_properties::target_folders::fail_with;

const GIT_DIRECTORY_NAME: &str = ".git";

pub fn is_shortened(address: &str) -> bool {
    encode_clone_folder_name(address).contains('.')
}

pub fn make_clone(
    cache_root: &Path,
    address: &str,
) -> Result<PathBuf, TestCaseError> {
    let folder = cached_clone_folder(cache_root, address);
    fs::create_dir_all(folder.join(GIT_DIRECTORY_NAME))
        .map_err(|problem| fail_with(&problem))?;
    Ok(folder)
}

pub fn record(folder: &Path, address: &str) -> Result<(), TestCaseError> {
    record_clone_address(folder, address)
        .map_err(|problem| fail_with(&problem))
}

pub fn list_or_fail(cache_root: &Path) -> Result<Vec<String>, TestCaseError> {
    list_cached_repositories(cache_root).map_err(|problem| fail_with(&problem))
}
