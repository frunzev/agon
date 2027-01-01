use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use agon_shared::git::{CloneWorktree, GitError, REMOTE_NAME};

use super::copy_staging::{StagedFiles, stage_visible_files};
use super::plain_git::PlainGit;
use super::rules::{TreeEntry, read_tree_entries};
use crate::projects::HiddenFiles;

const COPIED_COMMITS: &str = "--max-count=200";
const SHALLOW_FILE_NAME: &str = "shallow";
const SNAPSHOT_MESSAGE: &str = "agon";
const NAME_END: u8 = b'\0';
const LINE_END: &str = "\n";

#[derive(Debug)]
pub(super) struct PackedProject {
    pub(super) head: String,
    pub(super) tree: String,
    pub(super) snapshot: String,
    pub(super) default_head: Option<String>,
    pub(super) pushed_head: Option<String>,
    pub(super) cut_commits: Vec<u8>,
    pub(super) hidden_paths: Vec<u8>,
    pub(super) objects: Vec<u8>,
}

pub(super) async fn pack_project(
    worktree: &CloneWorktree,
    [default_branch, task_branch]: [&str; 2],
    hidden_files: &HiddenFiles,
    index: &Path,
) -> Result<PackedProject, GitError> {
    let git = PlainGit {
        worktree,
        index: Some(index),
    };
    let head = git.read(&["rev-parse", "--verify", "HEAD"]).await?;
    let StagedFiles { tree, hidden } =
        stage_visible_files(&git, &head, hidden_files).await?;
    let committing = ["commit-tree", &tree, "-p", &head, "-m"];
    let mut committing = committing.to_vec();
    committing.push(SNAPSHOT_MESSAGE);
    let snapshot = git.read(&committing).await?;
    let default_head = find_remote_head(&git, default_branch).await;
    let pushed_head = find_remote_head(&git, task_branch).await;

    let mut commits = list_commits(&git, &head).await?;
    for remote_head in default_head.iter().chain(&pushed_head) {
        commits.extend(list_commits(&git, remote_head).await?);
    }
    let cut_commits = find_cut_commits(worktree, &commits);
    let mut wanted_commits: Vec<String> = commits.into_keys().collect();
    wanted_commits.push(snapshot.clone());
    let objects = list_visible_objects(
        &git,
        &wanted_commits,
        &[&head, &snapshot],
        hidden_files,
    )
    .await?;

    let mut hidden_paths = Vec::new();
    for path in hidden {
        hidden_paths.extend(path.into_bytes());
        hidden_paths.push(NAME_END);
    }
    Ok(PackedProject {
        head,
        tree,
        snapshot,
        default_head,
        pushed_head,
        cut_commits,
        hidden_paths,
        objects,
    })
}

async fn find_remote_head(git: &PlainGit<'_>, branch: &str) -> Option<String> {
    let name = format!("refs/remotes/{REMOTE_NAME}/{branch}");
    let finding = ["rev-parse", "--verify", "--quiet", &name];
    git.read(&finding).await.ok()
}

async fn list_commits(
    git: &PlainGit<'_>,
    newest: &str,
) -> Result<BTreeMap<String, Vec<String>>, GitError> {
    let listing = ["rev-list", "--parents", COPIED_COMMITS, newest];
    let listed = git.read(&listing).await?;
    let mut commits = BTreeMap::new();
    for line in listed.lines() {
        let mut names = line.split(' ').map(str::to_owned);
        if let Some(commit) = names.next() {
            commits.insert(commit, names.collect());
        }
    }
    Ok(commits)
}

fn find_cut_commits(
    worktree: &CloneWorktree,
    commits: &BTreeMap<String, Vec<String>>,
) -> Vec<u8> {
    let known_cuts = worktree.clone_git_folder.join(SHALLOW_FILE_NAME);
    let known_cuts = fs::read_to_string(known_cuts).unwrap_or_default();
    let known_cuts: BTreeSet<&str> = known_cuts.lines().collect();
    let mut cut_commits = Vec::new();
    for (commit, parents) in commits {
        let is_cut = known_cuts.contains(commit.as_str())
            || parents.iter().any(|parent| !commits.contains_key(parent));
        if is_cut {
            cut_commits.extend(commit.bytes());
            cut_commits.extend(LINE_END.bytes());
        }
    }
    cut_commits
}

async fn list_visible_objects(
    git: &PlainGit<'_>,
    commits: &[String],
    shown_commits: &[&str],
    hidden_files: &HiddenFiles,
) -> Result<Vec<u8>, GitError> {
    let mut hidden_objects = BTreeSet::new();
    let mut shown_objects = BTreeSet::new();
    for commit in shown_commits {
        for entry in list_tree(git, commit).await? {
            if hidden_files.hides(&entry.path) {
                hidden_objects.insert(entry.object);
            } else {
                shown_objects.insert(entry.object);
            }
        }
    }

    let wanted = commits.join(LINE_END);
    let listing = ["rev-list", "--objects", "--no-walk=unsorted", "--stdin"];
    let listed = git.run(&listing, wanted.as_bytes()).await?;
    let trees = list_trees(git, &listed, hidden_files).await?;
    let mut objects = String::new();
    for line in String::from_utf8_lossy(&listed).lines() {
        let (object, path) = line.split_once(' ').unwrap_or((line, ""));
        let has_hidden_name = hidden_objects.contains(object)
            || (!path.is_empty() && hidden_files.hides(path));
        let is_left_out = has_hidden_name
            && !shown_objects.contains(object)
            && !trees.contains(object);
        if !is_left_out {
            objects.push_str(object);
            objects.push_str(LINE_END);
        }
    }
    Ok(objects.into_bytes())
}

async fn list_trees(
    git: &PlainGit<'_>,
    listed: &[u8],
    hidden_files: &HiddenFiles,
) -> Result<BTreeSet<String>, GitError> {
    let mut asked_objects = String::new();
    for line in String::from_utf8_lossy(listed).lines() {
        let Some((object, path)) = line.split_once(' ') else {
            continue;
        };
        if !path.is_empty() && hidden_files.hides(path) {
            asked_objects.push_str(object);
            asked_objects.push_str(LINE_END);
        }
    }
    let asking = ["cat-file", "--batch-check=%(objecttype) %(objectname)"];
    let answer = git.run(&asking, asked_objects.as_bytes()).await?;
    let mut trees = BTreeSet::new();
    for line in String::from_utf8_lossy(&answer).lines() {
        if let Some(tree) = line.strip_prefix("tree ") {
            trees.insert(tree.to_owned());
        }
    }
    Ok(trees)
}

pub(super) async fn list_tree(
    git: &PlainGit<'_>,
    commit: &str,
) -> Result<Vec<TreeEntry>, GitError> {
    let listing = ["ls-tree", "-r", "-z", "--full-tree", commit];
    let listed = git.run(&listing, &[]).await?;
    Ok(read_tree_entries(&String::from_utf8_lossy(&listed)))
}
