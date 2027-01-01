use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::os::unix::fs::MetadataExt;
use std::path::Path;

use agon_shared::git::{
    CloneWorktree, GitError, find_own_git_folder, run_git,
};
use thiserror::Error;

use crate::agents::features::edit_rules::rules::cut_out_left_rules;

const AGENTS_FILE_NAME: &str = "AGENTS.md";
const COMMITTED_AGENTS_FILE: &str = "HEAD:AGENTS.md";
const CHECKED_MARK_NAME: &str = "agon-left-rules-checked";

#[derive(Debug, Error)]
pub enum LeftRulesError {
    #[error(transparent)]
    Git(#[from] GitError),
    #[error(
        "could not take the rules of an earlier version out of AGENTS.md: {0}"
    )]
    File(#[from] io::Error),
}

pub fn note_free_of_left_rules(
    worktree: &CloneWorktree,
) -> Result<(), LeftRulesError> {
    let mark = find_own_git_folder(worktree)?.join(CHECKED_MARK_NAME);
    File::create(mark)?;
    Ok(())
}

pub async fn take_out_left_rules(
    worktree: &CloneWorktree,
) -> Result<(), LeftRulesError> {
    let mark = find_own_git_folder(worktree)?.join(CHECKED_MARK_NAME);
    if mark.try_exists()? {
        return Ok(());
    }

    let path = worktree.folder.join(AGENTS_FILE_NAME);
    if let Some(text) = read_plain_text(&path)? {
        let committed = read_committed_text(worktree).await?;
        let committed_text = committed.as_deref().unwrap_or_default();
        if let Some(kept_text) = cut_out_left_rules(&text, committed_text) {
            let is_needed =
                committed.is_some() || !kept_text.trim().is_empty();
            replace_file(&path, is_needed.then_some(&kept_text))?;
        }
    }
    note_free_of_left_rules(worktree)
}

async fn read_committed_text(
    worktree: &CloneWorktree,
) -> Result<Option<String>, GitError> {
    let listing = ["ls-tree", "--name-only", "HEAD", "--", AGENTS_FILE_NAME];
    if run_git(worktree, &listing).await?.trim().is_empty() {
        return Ok(None);
    }
    let showing = ["cat-file", "blob", COMMITTED_AGENTS_FILE];
    Ok(Some(run_git(worktree, &showing).await?))
}

fn read_plain_text(path: &Path) -> io::Result<Option<String>> {
    let seen = match fs::symlink_metadata(path) {
        Ok(seen) if seen.is_file() => seen,
        Ok(_) => return Ok(None),
        Err(problem) if problem.kind() == io::ErrorKind::NotFound => {
            return Ok(None);
        }
        Err(problem) => return Err(problem),
    };
    let mut file = File::open(path)?;
    let opened = file.metadata()?;
    if (seen.dev(), seen.ino()) != (opened.dev(), opened.ino()) {
        return Ok(None);
    }

    let mut content = Vec::new();
    file.read_to_end(&mut content)?;
    Ok(String::from_utf8(content).ok())
}

fn replace_file(path: &Path, text: Option<&String>) -> io::Result<()> {
    fs::remove_file(path)?;
    if let Some(text) = text {
        File::create_new(path)?.write_all(text.as_bytes())?;
    }
    Ok(())
}
