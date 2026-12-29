use std::fs;
use std::io;
use std::path::Path;

use crate::worktrees::WorktreeError;

pub(crate) fn is_real_folder(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_dir())
}

pub(crate) fn remove_folder(folder: &Path) -> Result<(), WorktreeError> {
    accept_missing_path(folder, fs::remove_dir_all(folder))
}

pub(crate) fn remove_empty_folder(folder: &Path) -> Result<(), WorktreeError> {
    accept_missing_path(folder, fs::remove_dir(folder))
}

pub(crate) fn remove_file(file: &Path) -> Result<(), WorktreeError> {
    accept_missing_path(file, fs::remove_file(file))
}

fn accept_missing_path(
    path: &Path,
    removal: io::Result<()>,
) -> Result<(), WorktreeError> {
    match removal {
        Ok(()) => Ok(()),
        Err(problem) if problem.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(source) => Err(WorktreeError::ChangeFolder {
            path: path.to_path_buf(),
            source,
        }),
    }
}
