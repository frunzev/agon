use std::path::{Path, PathBuf};
use std::process::Command;

use orchestration_core::repository_files::{
    FilePreview, RepositoryBranches, RepositoryEntry, RepositoryEntryKind,
    RepositoryFile, order_repository_entries,
};
use orchestration_core::repository_paths::{
    normalize_file_path, normalize_folder_path, split_file_path,
};

use crate::branch_names::TASK_BRANCH_PREFIX;
use crate::file_previews::{
    MAXIMUM_IMAGE_PREVIEW_BYTES, describe_file_preview,
};
use crate::git_folder_escapes::refuse_git_folder_escapes;
use crate::guarded_git::{guard_git, name_git_folders};
pub use crate::repository_read_error::RepositoryReadError;
use crate::task_worktree_files::{find_listed_worktree, read_worktree_file};
use crate::tree_records::{TreeRecord, parse_tree_record};
use crate::workspace_mounts::GIT_DIRECTORY_NAME;

const GIT_PROGRAM: &str = "git";
const OPTIONAL_LOCKS_VARIABLE: &str = "GIT_OPTIONAL_LOCKS";
const SWITCHED_OFF: &str = "0";
const LOCAL_BRANCHES: &str = "refs/heads/";
const REMOTE_BRANCHES: &str = "refs/remotes/origin/";
const REMOTE_HEAD: &str = "HEAD";
const CLONE_BRANCH_PLACES: [&str; 2] = [REMOTE_BRANCHES, LOCAL_BRANCHES];
const FOLDER_BRANCH_PLACES: [&str; 2] = [LOCAL_BRANCHES, REMOTE_BRANCHES];
const BRANCH_LISTING: [&str; 6] = [
    "for-each-ref",
    "--sort=refname",
    "--sort=-committerdate",
    "--format=%(refname)",
    "refs/heads",
    "refs/remotes/origin",
];
const TREE_LISTING: [&str; 3] = ["ls-tree", "--long", "-z"];
const WORKTREE_LISTING: [&str; 3] = ["worktree", "list", "--porcelain"];
const BLOB_READING: [&str; 2] = ["cat-file", "blob"];
const TREE_PATH_SEPARATOR: char = ':';
const RECORD_SEPARATOR: u8 = b'\0';
const LINE_SEPARATOR: u8 = b'\n';
const ARGUMENT_SEPARATOR: &str = " ";

#[derive(Debug)]
pub struct RepositoryReader {
    git_directory: PathBuf,
    branch_places: [&'static str; 2],
}

impl RepositoryReader {
    pub fn open(cached_clone: &Path) -> Result<Self, RepositoryReadError> {
        let reader =
            Self::open_with_places(cached_clone, CLONE_BRANCH_PLACES)?;
        refuse_git_folder_escapes(&reader.git_directory)?;
        Ok(reader)
    }

    pub fn open_own_folder(
        folder: &Path,
    ) -> Result<Self, RepositoryReadError> {
        Self::open_with_places(folder, FOLDER_BRANCH_PLACES)
    }

    fn open_with_places(
        folder: &Path,
        branch_places: [&'static str; 2],
    ) -> Result<Self, RepositoryReadError> {
        let git_directory = folder.join(GIT_DIRECTORY_NAME);
        if !is_real_directory(&git_directory) {
            return Err(RepositoryReadError::NoCopy);
        }
        Ok(Self {
            git_directory,
            branch_places,
        })
    }

    pub fn list_branches(
        &self,
    ) -> Result<RepositoryBranches, RepositoryReadError> {
        let mut branches = RepositoryBranches::default();
        for reference in self.list_references()? {
            let Some(name) = name_branch(&reference) else {
                continue;
            };
            let group = if name.starts_with(TASK_BRANCH_PREFIX) {
                &mut branches.task_branches
            } else {
                &mut branches.branches
            };
            if !group.iter().any(|listed| listed == name) {
                group.push(name.to_owned());
            }
        }
        Ok(branches)
    }

    pub fn list_folder(
        &self,
        branch: &str,
        folder: &str,
    ) -> Result<Vec<RepositoryEntry>, RepositoryReadError> {
        let folder = normalize_folder_path(folder)?;
        let reference = self.find_branch_reference(branch)?;
        let records = self.read_tree(&reference, &folder)?;
        let entries: Vec<RepositoryEntry> =
            records.into_iter().map(|record| record.entry).collect();
        Ok(order_repository_entries(&entries))
    }

    pub fn read_file(
        &self,
        branch: &str,
        path: &str,
    ) -> Result<RepositoryFile, RepositoryReadError> {
        let path = normalize_file_path(path)?;
        if let Some(worktree) = self.find_task_worktree(branch)? {
            return read_worktree_file(&worktree, &path);
        }
        let reference = self.find_branch_reference(branch)?;
        let (folder, name) = split_file_path(&path);
        let records = match self.read_tree(&reference, folder) {
            Ok(records) => records,
            Err(RepositoryReadError::NotAFolder(_)) => {
                return Err(RepositoryReadError::NotFound(path));
            }
            Err(problem) => return Err(problem),
        };
        let found =
            records.into_iter().find(|record| record.entry.name == name);
        let Some(record) = found else {
            return Err(RepositoryReadError::NotFound(path));
        };

        let size = record.entry.size.unwrap_or_default();
        let preview = match record.entry.kind {
            RepositoryEntryKind::Folder => {
                return Err(RepositoryReadError::NotAFile(path));
            }
            RepositoryEntryKind::Link => FilePreview::Link,
            RepositoryEntryKind::File
                if size > MAXIMUM_IMAGE_PREVIEW_BYTES =>
            {
                FilePreview::TooLarge
            }
            RepositoryEntryKind::File => {
                let content = self.run_git(&BLOB_READING, &record.object)?;
                describe_file_preview(&content)
            }
        };
        Ok(RepositoryFile {
            path,
            size,
            preview,
        })
    }

    fn find_task_worktree(
        &self,
        branch: &str,
    ) -> Result<Option<PathBuf>, RepositoryReadError> {
        if !branch.starts_with(TASK_BRANCH_PREFIX) {
            return Ok(None);
        }
        let listing = self.run_git_with(&WORKTREE_LISTING)?;
        let listing = String::from_utf8_lossy(&listing);
        Ok(find_listed_worktree(&listing, branch, &self.git_directory))
    }

    fn list_references(&self) -> Result<Vec<String>, RepositoryReadError> {
        let listing = self.run_git_with(&BRANCH_LISTING)?;
        let mut references = Vec::new();
        for reference in split_readable_texts(&listing, LINE_SEPARATOR) {
            references.push(reference.to_owned());
        }
        Ok(references)
    }

    fn find_branch_reference(
        &self,
        branch: &str,
    ) -> Result<String, RepositoryReadError> {
        let places = if branch.starts_with(TASK_BRANCH_PREFIX) {
            FOLDER_BRANCH_PLACES
        } else {
            self.branch_places
        };
        let references = self.list_references()?;
        places
            .map(|place| format!("{place}{branch}"))
            .into_iter()
            .find(|candidate| {
                let is_listed_branch = name_branch(candidate).is_some();
                is_listed_branch && references.contains(candidate)
            })
            .ok_or_else(|| RepositoryReadError::UnknownBranch(branch.into()))
    }

    fn read_tree(
        &self,
        reference: &str,
        folder: &str,
    ) -> Result<Vec<TreeRecord>, RepositoryReadError> {
        let tree = format!("{reference}{TREE_PATH_SEPARATOR}{folder}");
        let mut arguments = TREE_LISTING.to_vec();
        arguments.push(&tree);
        let listing = match self.run_git_with(&arguments) {
            Ok(listing) => listing,
            Err(RepositoryReadError::GitFailed { .. }) => {
                return Err(RepositoryReadError::NotAFolder(folder.into()));
            }
            Err(problem) => return Err(problem),
        };
        let listing_arguments = arguments.join(ARGUMENT_SEPARATOR);
        let mut records = Vec::new();
        for line in split_readable_texts(&listing, RECORD_SEPARATOR) {
            let Some(record) = parse_tree_record(line, &listing_arguments)?
            else {
                continue;
            };
            if is_addressable_name(&record.entry.name) {
                records.push(record);
            }
        }
        Ok(records)
    }

    fn run_git(
        &self,
        arguments: &[&str],
        object: &str,
    ) -> Result<Vec<u8>, RepositoryReadError> {
        let mut all_arguments = arguments.to_vec();
        all_arguments.push(object);
        self.run_git_with(&all_arguments)
    }

    fn run_git_with(
        &self,
        arguments: &[&str],
    ) -> Result<Vec<u8>, RepositoryReadError> {
        let output = Command::new(GIT_PROGRAM)
            .args(arguments)
            .envs(guard_git())
            .envs(name_git_folders(&self.git_directory, &self.git_directory))
            .env(OPTIONAL_LOCKS_VARIABLE, SWITCHED_OFF)
            .current_dir(&self.git_directory)
            .output()
            .map_err(RepositoryReadError::StartGit)?;
        if output.status.success() {
            return Ok(output.stdout);
        }
        Err(RepositoryReadError::GitFailed {
            arguments: arguments.join(ARGUMENT_SEPARATOR),
            output: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        })
    }
}

#[must_use]
pub fn is_real_directory(path: &Path) -> bool {
    path.symlink_metadata()
        .is_ok_and(|metadata| metadata.is_dir())
}

fn name_branch(reference: &str) -> Option<&str> {
    if let Some(name) = reference.strip_prefix(REMOTE_BRANCHES) {
        return (name != REMOTE_HEAD).then_some(name);
    }
    reference.strip_prefix(LOCAL_BRANCHES)
}

fn split_readable_texts(listing: &[u8], separator: u8) -> Vec<&str> {
    let mut texts = Vec::new();
    for piece in listing.split(|byte| *byte == separator) {
        let Ok(text) = std::str::from_utf8(piece) else {
            continue;
        };
        if !text.is_empty() {
            texts.push(text);
        }
    }
    texts
}

fn is_addressable_name(name: &str) -> bool {
    normalize_file_path(name).as_deref() == Ok(name)
}
