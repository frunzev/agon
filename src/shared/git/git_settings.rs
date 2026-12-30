use std::fs;
use std::io;
use std::path::Path;

use super::worktree_git::WorktreeError;
use crate::files::is_real_folder;

const HOOKS_FOLDER_NAME: &str = "hooks";
const CONFIGURATION_FILE_NAME: &str = "config";
pub const PROTECTED_GIT_SETTINGS: [&str; 2] =
    [HOOKS_FOLDER_NAME, CONFIGURATION_FILE_NAME];

pub fn make_git_settings_protectable(
    git_folder: &Path,
) -> Result<(), WorktreeError> {
    let hooks_folder = git_folder.join(HOOKS_FOLDER_NAME);
    if let Err(source) = fs::create_dir(&hooks_folder)
        && source.kind() != io::ErrorKind::AlreadyExists
    {
        let path = hooks_folder;
        return Err(WorktreeError::ChangeFolder { path, source });
    }
    if !is_real_folder(&hooks_folder) {
        return Err(WorktreeError::DisguisedGitSettings(hooks_folder));
    }

    let configuration = git_folder.join(CONFIGURATION_FILE_NAME);
    let is_real_file = configuration
        .symlink_metadata()
        .is_ok_and(|metadata| metadata.is_file());
    if !is_real_file {
        return Err(WorktreeError::DisguisedGitSettings(configuration));
    }
    Ok(())
}
