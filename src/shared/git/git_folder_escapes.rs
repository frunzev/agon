use std::fs::FileType;
use std::io;
use std::path::{Path, PathBuf};

use thiserror::Error;

use super::folder_entries::list_folder_entries;

pub(super) const COMMON_FOLDER_FILE_NAME: &str = "commondir";
const FOLDERS_GIT_NEVER_REWRITES: [&str; 2] = ["hooks", "info"];

#[derive(Debug, Error)]
pub enum GitFolderProblem {
    #[error("could not check the git folder {folder:?}: {source}")]
    Unreadable {
        folder: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("{0:?} leads git out of its own folder")]
    Escape(PathBuf),
}

pub fn refuse_git_folder_escapes(
    clone_git_folder: &Path,
) -> Result<(), GitFolderProblem> {
    let other_common_folder = clone_git_folder.join(COMMON_FOLDER_FILE_NAME);
    if other_common_folder.symlink_metadata().is_ok() {
        return Err(GitFolderProblem::Escape(other_common_folder));
    }

    let harmless_folders =
        FOLDERS_GIT_NEVER_REWRITES.map(|name| clone_git_folder.join(name));
    let mut unchecked_folders = vec![clone_git_folder.to_path_buf()];
    while let Some(folder) = unchecked_folders.pop() {
        let entries = list_entries(&folder).map_err(|source| {
            GitFolderProblem::Unreadable { folder, source }
        })?;
        for (path, file_type) in entries {
            if file_type.is_symlink() {
                return Err(GitFolderProblem::Escape(path));
            }
            if file_type.is_dir() && !harmless_folders.contains(&path) {
                unchecked_folders.push(path);
            }
        }
    }
    Ok(())
}

fn list_entries(folder: &Path) -> io::Result<Vec<(PathBuf, FileType)>> {
    let mut entries = Vec::new();
    for folder_entry in list_folder_entries(folder)? {
        entries.push((folder_entry.path(), folder_entry.file_type()?));
    }
    Ok(entries)
}
