use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use agon_modules::projects::{AgentAccess, Repository};
use agon_modules::tasks::{
    UnfinishedWorkError, commit_uncommitted_changes, read_repository_patch,
};
use agon_shared::git::{CloneWorktree, GitError};
use agon_shared::policies::ProtectedFiles;

use crate::support::runner::support::TestResult;

pub const TASK_BRANCH: &str = "task/work";

const GIT_TEST_SETTINGS: [&str; 8] = [
    "-c",
    "user.name=Runner Test",
    "-c",
    "user.email=runner@example.com",
    "-c",
    "commit.gpgsign=false",
    "-c",
    "core.hooksPath=/dev/null",
];
const DEFAULT_BRANCH: &str = "main";
const ORIGINS_FOLDER_NAME: &str = "origins";
const ORIGIN_OWNER: &str = "local.test/acme";
const GIT_FOLDER: &str = ".git";
const CLONE_FOLDER: &str = "cache/app";
const WORKTREE_FOLDER: &str = "work/app";

pub fn run_git(directory: &Path, arguments: &[&str]) -> TestResult<String> {
    let output = Command::new("git")
        .args(GIT_TEST_SETTINGS)
        .args(arguments)
        .current_dir(directory)
        .output()?;
    if !output.status.success() {
        let problem = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(problem.into());
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

pub fn create_bare_origin(
    root: &Path,
    name: &str,
    files: &[(&str, &str)],
) -> TestResult<PathBuf> {
    let seed = root.join("seeds").join(name);
    fs::create_dir_all(&seed)?;
    run_git(&seed, &["init", "--quiet", "--initial-branch=main"])?;
    fs::write(seed.join("README.md"), "hello")?;
    for (file_name, content) in files {
        let file = seed.join(file_name);
        fs::create_dir_all(file.parent().unwrap_or(&seed))?;
        fs::write(file, content)?;
    }
    run_git(&seed, &["add", "--all"])?;
    run_git(&seed, &["commit", "--quiet", "--message", "Start"])?;

    let origins = origins_folder(root);
    let origin = origins.join(format!("{ORIGIN_OWNER}/{name}.git"));
    let origin_parent = origin.parent().ok_or("the origin has no parent")?;
    fs::create_dir_all(origin_parent)?;
    let seed_text = seed.display().to_string();
    let origin_text = origin.display().to_string();
    run_git(
        &origins,
        &["clone", "--quiet", "--bare", &seed_text, &origin_text],
    )?;
    Ok(origin)
}

pub fn origins_folder(root: &Path) -> PathBuf {
    root.join(ORIGINS_FOLDER_NAME)
}

pub fn repository_at(origin: &Path, agent_access: AgentAccess) -> Repository {
    let name = origin.file_stem().unwrap_or_default().to_string_lossy();
    Repository {
        address: format!("{ORIGIN_OWNER}/{name}"),
        default_branch: DEFAULT_BRANCH.to_string(),
        agent_access,
    }
}

pub fn clone_working_copy(
    origin: &Path,
    destination: &Path,
) -> TestResult<PathBuf> {
    let parent = destination.parent().ok_or("no parent folder")?;
    fs::create_dir_all(parent)?;
    let origin_text = origin.display().to_string();
    let destination_text = destination.display().to_string();
    run_git(
        parent,
        &["clone", "--quiet", &origin_text, &destination_text],
    )?;
    Ok(destination.to_path_buf())
}

pub fn describe_own_clone(clone: &Path) -> CloneWorktree {
    CloneWorktree {
        folder: clone.to_path_buf(),
        clone_git_folder: clone.join(GIT_FOLDER),
    }
}

pub fn check_out_worktree(
    origin: &Path,
    root: &Path,
) -> TestResult<CloneWorktree> {
    let clone = clone_working_copy(origin, &root.join(CLONE_FOLDER))?;
    let worktree = root.join(WORKTREE_FOLDER);
    let worktree_text = worktree.display().to_string();
    let adding = ["worktree", "add", "-b", TASK_BRANCH, &worktree_text];
    run_git(&clone, &adding)?;
    Ok(CloneWorktree {
        folder: worktree,
        ..describe_own_clone(&clone)
    })
}

pub async fn read_work_patch(
    worktree: &CloneWorktree,
) -> Result<String, UnfinishedWorkError> {
    read_repository_patch(worktree, TASK_BRANCH, DEFAULT_BRANCH).await
}

pub fn commit_empty(directory: &Path, subject: &str) -> TestResult<()> {
    run_git(
        directory,
        &["commit", "--quiet", "--allow-empty", "--message", subject],
    )?;
    Ok(())
}

pub fn list_pushed_branches(origin: &Path) -> TestResult<Vec<String>> {
    let listing = ["branch", "--list", "--format=%(refname:short)"];
    let branches = run_git(origin, &listing)?;
    let mut pushed_branches = Vec::new();
    for branch in branches.lines() {
        if branch != DEFAULT_BRANCH {
            pushed_branches.push(branch.to_owned());
        }
    }
    Ok(pushed_branches)
}

pub fn list_server_commits(origin: &Path) -> TestResult<Vec<String>> {
    let listing = ["for-each-ref", "--format=%(objectname)", "refs/heads"];
    let commits = run_git(origin, &listing)?;
    Ok(commits.lines().map(ToString::to_string).collect())
}

pub fn list_commits(
    repository: &Path,
    commits: &str,
) -> TestResult<Vec<String>> {
    let listing = [
        "log",
        "--reverse",
        "--abbrev=7",
        "--format=%h %s",
        commits,
        "--",
    ];
    let listed = run_git(repository, &listing)?;
    Ok(listed.lines().map(ToString::to_string).collect())
}

pub fn list_pushed_commits(
    origin: &Path,
    branch: &str,
) -> TestResult<Vec<String>> {
    list_commits(origin, &format!("{DEFAULT_BRANCH}..{branch}"))
}

pub fn branch_subjects(
    origin: &Path,
    branch: &str,
) -> TestResult<Vec<String>> {
    let reference = format!("refs/heads/{branch}");
    let subjects =
        run_git(origin, &["log", "--reverse", "--format=%s", &reference])?;
    Ok(subjects.lines().map(ToString::to_string).collect())
}

pub async fn commit_changes(
    worktree: &CloneWorktree,
    subject: &str,
) -> Result<(), GitError> {
    let protected_files = ProtectedFiles::default();
    commit_uncommitted_changes(worktree, subject, &protected_files).await?;
    Ok(())
}
