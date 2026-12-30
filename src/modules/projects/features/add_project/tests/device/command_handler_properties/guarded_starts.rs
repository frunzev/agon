use std::path::Path;

use proptest::prelude::*;

use crate::add_project::device::command_handler_properties::git_desk::{
    FolderFiles, GuardedFolder, check_chosen_folder, write_files,
};
use crate::support::committed_files::list_committed_files;
use crate::support::property_failure::fail;

pub type FolderGuard = fn(&str) -> Result<GuardedFolder, TestCaseError>;

pub fn guard_with_files(
    guard: FolderGuard,
    chosen_name: &str,
    files: &FolderFiles,
) -> Result<GuardedFolder, TestCaseError> {
    let guarded = guard(chosen_name)?;
    write_files(&guarded.chosen, files).map_err(fail)?;
    Ok(guarded)
}

pub fn start_git_in_guarded(
    guard: FolderGuard,
    chosen_name: &str,
    files: &FolderFiles,
) -> Result<GuardedFolder, TestCaseError> {
    let guarded = guard_with_files(guard, chosen_name, files)?;
    check_chosen_folder(&guarded.chosen).map_err(fail)?;
    Ok(guarded)
}

pub fn check_every_file_committed(
    folder: &Path,
    files: &FolderFiles,
) -> Result<(), TestCaseError> {
    let committed = list_committed_files(folder).map_err(fail)?;

    let expected: Vec<String> = files.keys().cloned().collect();
    prop_assert_eq!(committed, expected);
    Ok(())
}
