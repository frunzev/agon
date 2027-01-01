use std::collections::BTreeMap;
use std::path::Path;

use agon_shared::git::CloneWorktree;

use super::SandboxCopyError;
use super::change_judging::{EntryJudge, Target};
use super::copy_staging::stage_files;
use super::file_writing::{WantedFiles, write_files};
use super::plain_git::PlainGit;
use super::rules::EntryRefusal;
use super::sandbox_knowledge::SandboxKnowledge;
use super::tree_comparing::compare_trees;
use super::version_merging::join_versions;
use crate::projects::HiddenFiles;

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct AppliedChanges {
    pub(super) judged: Vec<String>,
    pub(super) refused: Vec<(String, EntryRefusal)>,
}

pub(super) async fn apply_changes(
    worktree: &CloneWorktree,
    index: &Path,
    hidden_files: &HiddenFiles,
    knowledge: &mut SandboxKnowledge,
    [known_tree, new_tree]: [&str; 2],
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
    let mut own_changes = BTreeMap::new();
    for change in computer_changes {
        own_changes.insert(change.path.clone(), change);
    }

    let mut applied = AppliedChanges::default();
    let mut wanted = WantedFiles::default();
    for entry in sandbox_changes {
        applied.judged.push(entry.path.clone());
        let judging = EntryJudge {
            git: &git,
            hidden_files,
            knowledge,
        };
        let refusal = judging.find_refusal(&entry, Target::Files).await?;
        if let Some(refusal) = refusal {
            applied.refused.push((entry.path, refusal));
            continue;
        }
        let own_change = own_changes.remove(&entry.path);
        if entry.is_deletion() {
            if own_change.is_none() {
                wanted.removals.push(entry.path);
            }
            continue;
        }
        let joining =
            join_versions(&git, index, knowledge, &entry, own_change);
        wanted.versions.push(joining.await?);
    }
    let written = write_files(&git, wanted).await?;
    for version in written.versions {
        if hidden_files.hides(&version.path) {
            knowledge.remember_hidden_file(&version.path, &version.object);
        }
    }
    for path in written.in_the_way {
        applied
            .refused
            .push((path, EntryRefusal::SomethingInTheWay));
    }
    Ok(applied)
}
