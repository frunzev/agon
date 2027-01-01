use std::io;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use agon_shared::git::{
    CloneWorktree, GitError, guard_git, prepare_git, run_git,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::process::Command;
use tokio::time::timeout;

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
pub(super) const LONGEST_ANSWER: u64 = 256 * 1024 * 1024;
const LONGEST_RUN: Duration = Duration::from_mins(15);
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
        self.run_within(arguments, input, LONGEST_ANSWER).await
    }

    pub(super) async fn run_within(
        &self,
        arguments: &[&str],
        input: &[u8],
        longest_answer: u64,
    ) -> Result<Vec<u8>, GitError> {
        let mut git = self.prepare(arguments)?;
        finish(&mut git, input, longest_answer)
            .await
            .map_err(|problem| GitError::Failed {
                arguments: arguments.join(" "),
                output: problem.to_string(),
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

pub(super) async fn finish(
    git: &mut Command,
    input: &[u8],
    longest_answer: u64,
) -> io::Result<Vec<u8>> {
    timeout(LONGEST_RUN, finish_in_time(git, input, longest_answer)).await?
}

async fn finish_in_time(
    git: &mut Command,
    input: &[u8],
    longest_answer: u64,
) -> io::Result<Vec<u8>> {
    let mut running = git.spawn()?;
    let mut git_input =
        running.stdin.take().ok_or(io::ErrorKind::BrokenPipe)?;
    let printed = running.stdout.take().ok_or(io::ErrorKind::BrokenPipe)?;
    let writing = async move {
        let written = git_input.write_all(input).await;
        drop(git_input);
        written
    };
    let reading = async move {
        let mut answer = Vec::new();
        let mut printed = printed.take(longest_answer);
        printed.read_to_end(&mut answer).await.map(|_| answer)
    };
    let (written, answer, ending) =
        tokio::join!(writing, reading, running.wait_with_output());
    let (answer, ending) = (answer?, ending?);
    if answer.len() as u64 == longest_answer {
        return Err(io::Error::other("git has too much to tell"));
    }
    if !ending.status.success() {
        let reason = String::from_utf8_lossy(&ending.stderr);
        return Err(io::Error::other(reason.trim().to_owned()));
    }
    written?;
    Ok(answer)
}
