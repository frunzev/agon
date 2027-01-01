use std::collections::BTreeSet;

use agon_shared::git::{CloneWorktree, locate_live_index};

use super::SandboxCopyError;
use super::change_judging::{EntryJudge, Target};
use super::plain_git::PlainGit;
use super::rules::ChangedEntry;
use super::sandbox_knowledge::SandboxKnowledge;
use super::tree_comparing::compare_trees;
use crate::projects::HiddenFiles;

const MOST_NEW_COMMITS: usize = 200;

#[derive(Debug)]
pub(super) struct CommitPath<'copy> {
    pub(super) branch: &'copy str,
    pub(super) known_head: &'copy str,
    pub(super) remote_heads: &'copy [String],
    pub(super) new_head: &'copy str,
}

pub(super) async fn follow_commits(
    worktree: &CloneWorktree,
    commits: &CommitPath<'_>,
    hidden_files: &HiddenFiles,
    knowledge: &SandboxKnowledge,
) -> Result<bool, SandboxCopyError> {
    let CommitPath {
        branch,
        known_head,
        new_head,
        ..
    } = *commits;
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
    if !are_harmless(&git, commits, hidden_files, knowledge).await? {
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

async fn are_harmless(
    git: &PlainGit<'_>,
    commits: &CommitPath<'_>,
    hidden_files: &HiddenFiles,
    knowledge: &SandboxKnowledge,
) -> Result<bool, SandboxCopyError> {
    let limit = format!("--max-count={}", MOST_NEW_COMMITS + 1);
    let mut known_commits = vec![format!("^{}", commits.known_head)];
    for remote_head in commits.remote_heads {
        known_commits.push(format!("^{remote_head}"));
    }
    let listing = ["rev-list", "--parents", &limit, commits.new_head];
    let mut listing = listing.to_vec();
    listing.extend(known_commits.iter().map(String::as_str));
    let listed = git.read(&listing).await?;
    if listed.lines().count() > MOST_NEW_COMMITS {
        return Ok(false);
    }
    let judge = EntryJudge {
        git,
        hidden_files,
        knowledge,
    };
    for line in listed.lines() {
        let names: Vec<&str> = line.split(' ').collect();
        if !names.iter().all(|name| knowledge.has_object(name)) {
            return Ok(false);
        }
        let [commit, parents @ ..] = names.as_slice() else {
            continue;
        };
        for entry in list_own_changes(git, commit, parents).await? {
            let refusal = judge.find_refusal(&entry, Target::History).await?;
            if refusal.is_some() {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

async fn find_tree(
    git: &PlainGit<'_>,
    commit: &str,
) -> Result<String, SandboxCopyError> {
    let tree = format!("{commit}^{{tree}}");
    Ok(git.read(&["rev-parse", &tree]).await?)
}

async fn list_own_changes(
    git: &PlainGit<'_>,
    commit: &str,
    parents: &[&str],
) -> Result<Vec<ChangedEntry>, SandboxCopyError> {
    let Some((first_parent, other_parents)) = parents.split_first() else {
        return Err(SandboxCopyError::Damaged);
    };
    let tree = find_tree(git, commit).await?;
    let first_tree = find_tree(git, first_parent).await?;
    let mut own_changes = compare_trees(git, &first_tree, &tree).await?;
    for parent in other_parents {
        let parent_tree = find_tree(git, parent).await?;
        let changes = compare_trees(git, &parent_tree, &tree).await?;
        let changed_paths: BTreeSet<String> =
            changes.into_iter().map(|change| change.path).collect();
        own_changes.retain(|change| changed_paths.contains(&change.path));
    }
    Ok(own_changes)
}
