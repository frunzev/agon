use std::io;
use std::path::Path;
use std::process::Stdio;

use agon_shared::git::{
    CloneWorktree, GitError, guard_git, prepare_git, run_git,
};
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

use crate::tasks::features::run_task::{COMMITTER_EMAIL, COMMITTER_NAME};

const INDEX_FILE_VARIABLE: &str = "GIT_INDEX_FILE";
const OWN_VARIABLES: [(&str, &str); 7] = [
    ("GIT_CONFIG_GLOBAL", "/dev/null"),
    ("GIT_CONFIG_NOSYSTEM", "1"),
    ("GIT_NO_LAZY_FETCH", "1"),
    ("GIT_AUTHOR_NAME", COMMITTER_NAME),
    ("GIT_AUTHOR_EMAIL", COMMITTER_EMAIL),
    ("GIT_COMMITTER_NAME", COMMITTER_NAME),
    ("GIT_COMMITTER_EMAIL", COMMITTER_EMAIL),
];
const IGNORED_FILES_QUESTION: [&str; 4] =
    ["config", "--type=path", "--get", "core.excludesFile"];

#[derive(Clone, Copy, Debug)]
pub(super) struct PlainGit<'worktree> {
    pub(super) worktree: &'worktree CloneWorktree,
    pub(super) index: Option<&'worktree Path>,
}

impl PlainGit<'_> {
    pub(super) async fn read(
        &self,
        arguments: &[&str],
    ) -> Result<String, GitError> {
        let written = self.run(arguments, &[]).await?;
        Ok(String::from_utf8_lossy(&written).trim_end().to_owned())
    }

    pub(super) async fn run(
        &self,
        arguments: &[&str],
        input: &[u8],
    ) -> Result<Vec<u8>, GitError> {
        let mut git = self.prepare(arguments)?;
        let feeding = feed(&mut git, input).await;
        let output = feeding.map_err(GitError::Start)?;
        if output.status.success() {
            return Ok(output.stdout);
        }
        Err(GitError::Failed {
            arguments: arguments.join(" "),
            output: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        })
    }

    pub(super) fn prepare(
        &self,
        arguments: &[&str],
    ) -> Result<Command, GitError> {
        let mut git = prepare_git(self.worktree, guard_git(), arguments)?;
        git.envs(OWN_VARIABLES)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        if let Some(index) = self.index {
            git.env(INDEX_FILE_VARIABLE, index);
        }
        Ok(git)
    }
}

pub(super) async fn describe_ignored_files(
    worktree: &CloneWorktree,
) -> String {
    let answer = run_git(worktree, &IGNORED_FILES_QUESTION).await;
    let list = answer.unwrap_or_default();
    format!("core.excludesFile={}", list.trim_end())
}

async fn feed(
    git: &mut Command,
    input: &[u8],
) -> io::Result<std::process::Output> {
    let mut running = git.spawn()?;
    let mut git_input =
        running.stdin.take().ok_or(io::ErrorKind::BrokenPipe)?;
    let writing = async move {
        let written = git_input.write_all(input).await;
        drop(git_input);
        written
    };
    let (written, output) = tokio::join!(writing, running.wait_with_output());
    let output = output?;
    if output.status.success() {
        written?;
    }
    Ok(output)
}
