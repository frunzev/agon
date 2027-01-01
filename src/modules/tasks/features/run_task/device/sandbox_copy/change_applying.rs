use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Component, Path};

use agon_shared::git::{CloneWorktree, locate_live_index};

use super::SandboxCopyError;
use super::copy_staging::{describe_entry, describe_removal, stage_files};
use super::plain_git::PlainGit;
use super::rules::{
    ChangedEntry, EntryFacts, EntryRefusal, TreeEntry, find_refusal,
    read_changed_entries,
};
use crate::projects::HiddenFiles;

const LONGEST_LINK: usize = 4096;
const MERGE_NAMES: [&str; 3] = ["computer", "before", "sandbox"];

type ChangesByPath = BTreeMap<String, ChangedEntry>;

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct AppliedChanges {
    pub(super) refused: Vec<(String, EntryRefusal)>,
}

pub(super) async fn apply_changes(
    worktree: &CloneWorktree,
    index: &Path,
    hidden_files: &HiddenFiles,
    known_tree: &str,
    new_tree: &str,
) -> Result<AppliedChanges, SandboxCopyError> {
    let git = PlainGit {
        worktree,
        index: Some(index),
    };
    let sandbox_changes = compare_trees(&git, known_tree, new_tree).await?;
    if sandbox_changes.is_empty() {
        return Ok(AppliedChanges::default());
    }
    stage_files(&git, hidden_files).await?;
    let computer_tree = git.read(&["write-tree"]).await?;
    let computer_changes =
        compare_trees(&git, known_tree, &computer_tree).await?;
    let mut computer_changes = index_by_path(computer_changes);

    let mut applied = AppliedChanges::default();
    let mut wanted_entries = String::new();
    for entry in sandbox_changes {
        let refusal = check_entry(&git, &entry, hidden_files).await?;
        if let Some(refusal) = refusal {
            applied.refused.push((entry.path, refusal));
            continue;
        }
        let own_change = computer_changes.remove(&entry.path);
        let wanted = join_changes(&git, index, &entry, own_change).await?;
        wanted_entries.push_str(&wanted);
    }
    if wanted_entries.is_empty() {
        return Ok(applied);
    }
    write_entries(&git, index, &wanted_entries).await?;
    Ok(applied)
}

pub(super) async fn follow_commits(
    worktree: &CloneWorktree,
    branch: &str,
    known_head: &str,
    new_head: &str,
) -> Result<bool, SandboxCopyError> {
    let git = PlainGit {
        worktree,
        index: None,
    };
    let own_head = git.read(&["rev-parse", "--verify", "HEAD"]).await?;
    let extending = ["merge-base", "--is-ancestor", known_head, new_head];
    let extends_known_head = git.run(&extending, &[]).await.is_ok();
    if own_head != known_head || !extends_known_head {
        return Ok(false);
    }
    let branch_name = format!("refs/heads/{branch}");
    let moving = ["update-ref", &branch_name, new_head, known_head];
    git.run(&moving, &[]).await?;
    let live_index = locate_live_index(worktree)?;
    let live_git = PlainGit {
        worktree,
        index: Some(&live_index),
    };
    live_git.run(&["read-tree", new_head], &[]).await?;
    Ok(true)
}

async fn compare_trees(
    git: &PlainGit<'_>,
    old_tree: &str,
    new_tree: &str,
) -> Result<Vec<ChangedEntry>, SandboxCopyError> {
    let comparing = ["diff-tree", "-r", "-z", "--raw", "--no-renames"];
    let mut comparing = comparing.to_vec();
    comparing.extend([old_tree, new_tree]);
    let compared = git.run(&comparing, &[]).await?;
    let listing = String::from_utf8(compared)
        .map_err(|_| SandboxCopyError::UnreadableName)?;
    Ok(read_changed_entries(&listing))
}

fn index_by_path(changes: Vec<ChangedEntry>) -> ChangesByPath {
    let mut changes_by_path = ChangesByPath::new();
    for change in changes {
        changes_by_path.insert(change.path.clone(), change);
    }
    changes_by_path
}

async fn check_entry(
    git: &PlainGit<'_>,
    entry: &ChangedEntry,
    hidden_files: &HiddenFiles,
) -> Result<Option<EntryRefusal>, SandboxCopyError> {
    let path = Path::new(&entry.path);
    let is_plain = path
        .components()
        .all(|component| matches!(component, Component::Normal(_)));
    if !is_plain {
        return Err(SandboxCopyError::UnreadableName);
    }
    let link_target = if entry.is_link() {
        read_link_target(git, &entry.new_object).await?
    } else {
        None
    };
    let own_file = git.worktree.folder.join(path);
    let facts = EntryFacts {
        is_hidden: hidden_files.hides(&entry.path),
        exists_on_computer: own_file.symlink_metadata().is_ok(),
        link_target: link_target.as_deref(),
    };
    Ok(find_refusal(entry, facts))
}

async fn read_link_target(
    git: &PlainGit<'_>,
    object: &str,
) -> Result<Option<String>, SandboxCopyError> {
    let size = git.read(&["cat-file", "-s", object]).await?;
    let is_short = size.parse().is_ok_and(|size: usize| size <= LONGEST_LINK);
    if !is_short {
        return Ok(None);
    }
    let target = git.run(&["cat-file", "blob", object], &[]).await?;
    Ok(String::from_utf8(target).ok())
}

async fn join_changes(
    git: &PlainGit<'_>,
    index: &Path,
    entry: &ChangedEntry,
    own_change: Option<ChangedEntry>,
) -> Result<String, SandboxCopyError> {
    if entry.is_deletion() {
        let is_changed_here =
            own_change.is_some_and(|own_change| !own_change.is_deletion());
        if is_changed_here {
            return Ok(String::new());
        }
        return Ok(describe_removal(&entry.new_object, &entry.path));
    }
    let mut wanted = TreeEntry {
        path: entry.path.clone(),
        mode: entry.new_mode.clone(),
        object: entry.new_object.clone(),
    };
    if let Some(own_change) = own_change
        && own_change.is_plain_change()
        && entry.is_plain_change()
    {
        let versions = [
            own_change.new_object.as_str(),
            entry.old_object.as_str(),
            entry.new_object.as_str(),
        ];
        let merged = merge_versions(git, index, versions).await?;
        wanted.object = merged.unwrap_or(wanted.object);
    }
    Ok(describe_entry(&wanted))
}

async fn merge_versions(
    git: &PlainGit<'_>,
    index: &Path,
    versions: [&str; 3],
) -> Result<Option<String>, SandboxCopyError> {
    let folder = index.with_extension("merge");
    fs::create_dir_all(&folder)?;
    let merging = merge_in_folder(git, &folder, versions).await;
    fs::remove_dir_all(&folder)?;
    merging
}

async fn merge_in_folder(
    git: &PlainGit<'_>,
    folder: &Path,
    versions: [&str; 3],
) -> Result<Option<String>, SandboxCopyError> {
    let mut files = Vec::new();
    for (name, version) in MERGE_NAMES.iter().zip(versions) {
        let contents = git.run(&["cat-file", "blob", version], &[]).await?;
        let file = folder.join(name);
        fs::write(&file, contents)?;
        files.push(file.display().to_string());
    }
    let mut merging = vec!["merge-file", "-p", "--quiet", "--theirs"];
    merging.extend(files.iter().map(String::as_str));
    let Ok(merged) = git.run(&merging, &[]).await else {
        return Ok(None);
    };
    let storing = ["hash-object", "-w", "--stdin"];
    let stored = git.run(&storing, &merged).await?;
    let object = String::from_utf8_lossy(&stored).trim().to_owned();
    Ok(Some(object))
}

async fn write_entries(
    git: &PlainGit<'_>,
    index: &Path,
    wanted_entries: &str,
) -> Result<(), SandboxCopyError> {
    let next_index = index.with_extension("next");
    fs::copy(index, &next_index)?;
    let next_git = PlainGit {
        index: Some(&next_index),
        ..*git
    };
    let replacing = ["update-index", "-z", "--index-info"];
    let replaced = next_git.run(&replacing, wanted_entries.as_bytes()).await;
    let written = match replaced {
        Ok(_) => next_git.read(&["write-tree"]).await,
        Err(problem) => Err(problem),
    };
    remove_if_present(&next_index)?;
    let wanted_tree = written?;
    let updating = ["read-tree", "--reset", "-u", &wanted_tree];
    git.run(&updating, &[]).await?;
    Ok(())
}

pub(super) fn remove_if_present(file: &Path) -> Result<(), io::Error> {
    match fs::remove_file(file) {
        Err(problem) if problem.kind() != io::ErrorKind::NotFound => {
            Err(problem)
        }
        _ => Ok(()),
    }
}
