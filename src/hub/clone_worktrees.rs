use std::fs;
use std::path::{Path, PathBuf};

use crate::folder_removal::is_real_folder;
use crate::git_folder_escapes::COMMON_FOLDER_FILE_NAME;
use crate::workspace_mounts::GIT_DIRECTORY_NAME;

const GIT_FOLDER_LABEL: &str = "gitdir: ";
pub(crate) const WORKTREE_RECORDS_FOLDER: &str = "worktrees";
const CLONE_SEEN_FROM_RECORD: &str = "../..\n";
const NAMED_WORKTREE_FILE_NAME: &str = "gitdir";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CloneWorktree {
    pub folder: PathBuf,
    pub clone_git_folder: PathBuf,
}

impl CloneWorktree {
    #[must_use]
    pub fn find_git_folder(&self) -> Option<PathBuf> {
        if !is_real_folder(&self.folder) {
            return None;
        }
        let clone_git_folder = self.clone_git_folder.canonicalize().ok()?;
        let git_entry = self.folder.join(GIT_DIRECTORY_NAME);
        if is_real_folder(&git_entry) {
            let own_git_folder = git_entry.canonicalize().ok()?;
            return (own_git_folder == clone_git_folder)
                .then_some(own_git_folder);
        }

        let record = read_worktree_record(&self.folder, &git_entry)?;
        let records_folder = clone_git_folder.join(WORKTREE_RECORDS_FOLDER);
        let is_own_record = record.parent() == Some(records_folder.as_path());
        (is_own_record && names_its_clone(&record)).then_some(record)
    }

    pub(crate) fn is_named_by_its_clone(&self) -> bool {
        let record = self.find_git_folder();
        let named_git_file =
            record.and_then(|record| find_named_git_file(&record));
        let own_git_file = self.folder.join(GIT_DIRECTORY_NAME);
        named_git_file.is_some_and(|named_file| named_file == own_git_file)
    }
}

fn find_named_git_file(record: &Path) -> Option<PathBuf> {
    let named = read_plain_file(&record.join(NAMED_WORKTREE_FILE_NAME))?;
    record.join(named.trim_end()).canonicalize().ok()
}

fn names_its_clone(record: &Path) -> bool {
    let common_folder = read_plain_file(&record.join(COMMON_FOLDER_FILE_NAME));
    common_folder.is_some_and(|named| named == CLONE_SEEN_FROM_RECORD)
}

fn read_worktree_record(folder: &Path, git_entry: &Path) -> Option<PathBuf> {
    let label = read_plain_file(git_entry)?;
    let named_record = label.trim_end().strip_prefix(GIT_FOLDER_LABEL)?;
    folder.join(named_record).canonicalize().ok()
}

fn read_plain_file(path: &Path) -> Option<String> {
    let metadata = path.symlink_metadata().ok()?;
    if !metadata.is_file() {
        return None;
    }
    fs::read_to_string(path).ok()
}
