use super::SandboxCopyError;
use super::plain_git::PlainGit;
use super::rules::{ChangedEntry, FolderPair, read_folder_changes};

const LONGEST_COMPARISON: u64 = 128 * 1024 * 1024;
const MOST_CHANGES: usize = 250_000;
const DEEPEST_FOLDER: usize = 256;

pub(super) async fn compare_trees(
    git: &PlainGit<'_>,
    old_tree: &str,
    new_tree: &str,
) -> Result<Vec<ChangedEntry>, SandboxCopyError> {
    let empty_tree = ["hash-object", "-t", "tree", "--stdin"];
    let empty_tree = git.read(&empty_tree).await?;
    let comparing = ["diff-tree", "--stdin", "-z", "--raw", "--no-renames"];
    let mut changes = Vec::new();
    let mut folders = vec![FolderPair {
        path: String::new(),
        old_tree: old_tree.to_owned(),
        new_tree: new_tree.to_owned(),
    }];
    for _level in 0..DEEPEST_FOLDER {
        if folders.is_empty() {
            return Ok(changes);
        }
        let mut asked_pairs = String::new();
        for FolderPair {
            old_tree, new_tree, ..
        } in &folders
        {
            asked_pairs.extend([old_tree, " ", new_tree, "\n"]);
        }
        let asked_pairs = asked_pairs.as_bytes();
        let listing = git
            .run_within(&comparing, asked_pairs, LONGEST_COMPARISON)
            .await?;
        let listing = String::from_utf8_lossy(&listing);
        let found = read_folder_changes(&listing, &folders, &empty_tree)
            .ok_or(SandboxCopyError::Damaged)?;
        changes.extend(found.entries);
        folders = found.folders;
        if changes.len() + folders.len() > MOST_CHANGES {
            return Err(SandboxCopyError::TooMuch);
        }
    }
    Err(SandboxCopyError::TooMuch)
}
