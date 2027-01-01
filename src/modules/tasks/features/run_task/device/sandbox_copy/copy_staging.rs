use std::collections::BTreeSet;

use agon_shared::git::GitError;

use super::plain_git::{PlainGit, describe_ignored_files};
use super::project_packing::list_tree;
use super::rules::TreeEntry;
use crate::projects::HiddenFiles;
use crate::tasks::features::run_task::{
    exclude_path, list_nested_repositories,
};

const EVERYTHING: &str = ".\0";

#[derive(Debug)]
pub(super) struct StagedFiles {
    pub(super) tree: String,
    pub(super) hidden: Vec<String>,
}

pub(super) async fn stage_visible_files(
    git: &PlainGit<'_>,
    head: &str,
    hidden_files: &HiddenFiles,
) -> Result<StagedFiles, GitError> {
    stage_files(git, hidden_files).await?;
    let staged = git.run(&["ls-files", "-z"], &[]).await?;
    let mut hidden_entries = String::new();
    for path in keep_hidden(read_names(&staged), hidden_files)? {
        hidden_entries.push_str(&describe_removal(head, &path));
    }
    let mut hidden = Vec::new();
    for entry in list_tree(git, head).await? {
        if hidden_files.hides(&entry.path) {
            require_readable(&entry.path)?;
            hidden_entries.push_str(&describe_entry(&entry));
            hidden.push(entry.path);
        }
    }
    let replacing = ["update-index", "-z", "--index-info"];
    git.run(&replacing, hidden_entries.as_bytes()).await?;
    let tree = git.read(&["write-tree"]).await?;
    Ok(StagedFiles { tree, hidden })
}

pub(super) async fn stage_files(
    git: &PlainGit<'_>,
    hidden_files: &HiddenFiles,
) -> Result<(), GitError> {
    let ignored_files = describe_ignored_files(git.worktree).await;
    let listing = ["-c", &ignored_files, "ls-files", "-z"];
    let mut listing = listing.to_vec();
    listing.extend(["--cached", "--others", "--exclude-standard"]);
    let listed = git.run(&listing, &[]).await?;
    let hidden = keep_hidden(read_names(&listed), hidden_files)?;
    let mut left_out = BTreeSet::from_iter(hidden);
    if let Some(index) = git.index {
        let nested = list_nested_repositories(git.worktree, index).await?;
        left_out.extend(nested);
    }
    let mut wanted_paths = EVERYTHING.to_owned();
    for path in left_out {
        wanted_paths.push_str(&exclude_path(&path));
        wanted_paths.push('\0');
    }
    let mut staging = vec!["-c", ignored_files.as_str(), "add", "--all"];
    staging.extend(["--pathspec-from-file=-", "--pathspec-file-nul"]);
    git.run(&staging, wanted_paths.as_bytes()).await?;
    Ok(())
}

pub(super) fn describe_removal(any_object: &str, path: &str) -> String {
    let no_object = "0".repeat(any_object.len());
    format!("0 {no_object}\t{path}\0")
}

pub(super) fn describe_entry(entry: &TreeEntry) -> String {
    let TreeEntry { mode, object, path } = entry;
    format!("{mode} {object}\t{path}\0")
}

fn keep_hidden(
    mut names: Vec<String>,
    hidden_files: &HiddenFiles,
) -> Result<Vec<String>, GitError> {
    names.retain(|name| hidden_files.hides(name));
    for name in &names {
        require_readable(name)?;
    }
    Ok(names)
}

fn require_readable(name: &str) -> Result<(), GitError> {
    if name.contains(char::REPLACEMENT_CHARACTER) {
        return Err(GitError::UnreadableName(name.to_owned()));
    }
    Ok(())
}

pub(super) fn read_names(listed: &[u8]) -> Vec<String> {
    let listed = String::from_utf8_lossy(listed);
    let names = listed.split('\0').filter(|name| !name.is_empty());
    names.map(str::to_owned).collect()
}
