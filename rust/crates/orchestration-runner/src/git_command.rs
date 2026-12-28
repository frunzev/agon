use std::io;
use std::path::{Path, PathBuf};
use std::process::{Output, Stdio};

use orchestration_hub::clone_worktrees::CloneWorktree;
use orchestration_hub::command_specification::CommandSpecification;
use orchestration_hub::git_folder_escapes::{
    GitFolderProblem, refuse_git_folder_escapes,
};
use orchestration_hub::guarded_git::{
    GitEnvironment, guard_git, guard_git_push, name_git_folders,
};
use orchestration_hub::process_supervisor::{ProcessExit, SupervisorError};
use thiserror::Error;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

use crate::ended_process::run_to_its_end;

pub(crate) const REMOTE_NAME: &str = "origin";
pub(crate) const CHECKED_OUT_COMMIT: &str = "HEAD";

const GIT_PROGRAM: &str = "git";
const PUSH_COMMAND: &str = "push";
const HOOKS_QUESTION: [&str; 3] = ["rev-parse", "--git-path", "hooks"];
const WORKING_FOLDER_VARIABLE: &str = "GIT_WORK_TREE";
const INDEX_FILE_VARIABLE: &str = "GIT_INDEX_FILE";
const LIVE_INDEX_NAME: &str = "index";
const ARGUMENT_SEPARATOR: &str = " ";

#[derive(Debug, Error)]
pub enum GitError {
    #[error("could not start git: {0}")]
    Start(#[source] io::Error),
    #[error("git {arguments} failed: {output}")]
    Failed { arguments: String, output: String },
    #[error("{0} has no git repository of its own")]
    NoOwnRepository(String),
    #[error(transparent)]
    GitFolder(#[from] GitFolderProblem),
    #[error(transparent)]
    Process(#[from] SupervisorError),
    #[error("a repository inside {0} has an unreadable name")]
    UnreadableName(String),
}

pub(crate) async fn run_git(
    worktree: &CloneWorktree,
    arguments: &[&str],
) -> Result<String, GitError> {
    let git = prepare_git(worktree, guard_git(), arguments)?;
    let output = finish_git(git, arguments).await?;
    Ok(String::from_utf8_lossy(&output).into_owned())
}

pub(crate) async fn run_git_with_input(
    worktree: &CloneWorktree,
    arguments: &[&str],
    input: &str,
) -> Result<String, GitError> {
    let git = prepare_git(worktree, guard_git(), arguments)?;
    let output = feed_git(git, input).await.map_err(GitError::Start)?;
    let written_bytes = take_written_bytes(output, arguments)?;
    Ok(String::from_utf8_lossy(&written_bytes).into_owned())
}

pub(crate) async fn run_git_with_index(
    worktree: &CloneWorktree,
    index_file: &Path,
    arguments: &[&str],
) -> Result<Vec<u8>, GitError> {
    let mut git = prepare_git(worktree, guard_git(), arguments)?;
    git.env(INDEX_FILE_VARIABLE, index_file);
    finish_git(git, arguments).await
}

pub(crate) async fn push_to_origin(
    worktree: &CloneWorktree,
    refspec: &str,
) -> Result<(), GitError> {
    let arguments = [PUSH_COMMAND, REMOTE_NAME, refspec];
    let guard = guard_push(worktree).await?;
    let command = describe_git(worktree, guard, &arguments)?;
    let pushing = run_to_its_end(&command).await?;
    if pushing.exit == ProcessExit::Succeeded {
        return Ok(());
    }
    Err(GitError::Failed {
        arguments: arguments.join(ARGUMENT_SEPARATOR),
        output: pushing.output,
    })
}

pub async fn guard_push(
    worktree: &CloneWorktree,
) -> Result<GitEnvironment, GitError> {
    let asking = prepare_git(worktree, guard_git_push(), &HOOKS_QUESTION)?;
    let hooks_folder = finish_git(asking, &HOOKS_QUESTION).await?;
    Ok(choose_push_guard(&String::from_utf8_lossy(&hooks_folder)))
}

#[must_use]
pub fn choose_push_guard(hooks_folder: &str) -> GitEnvironment {
    if Path::new(hooks_folder).is_absolute() {
        return guard_git_push();
    }
    guard_git()
}

pub(crate) fn locate_live_index(
    worktree: &CloneWorktree,
) -> Result<PathBuf, GitError> {
    Ok(find_own_git_folder(worktree)?.join(LIVE_INDEX_NAME))
}

pub(crate) fn find_own_git_folder(
    worktree: &CloneWorktree,
) -> Result<PathBuf, GitError> {
    worktree.find_git_folder().ok_or_else(|| {
        let folder = worktree.folder.display().to_string();
        GitError::NoOwnRepository(folder)
    })
}

fn prepare_git(
    worktree: &CloneWorktree,
    guard: GitEnvironment,
    arguments: &[&str],
) -> Result<Command, GitError> {
    let command = describe_git(worktree, guard, arguments)?;
    let mut git = Command::new(command.program);
    git.args(command.arguments)
        .envs(command.environment)
        .current_dir(&worktree.folder);
    Ok(git)
}

fn describe_git(
    worktree: &CloneWorktree,
    guard: GitEnvironment,
    arguments: &[&str],
) -> Result<CommandSpecification, GitError> {
    let git_folder = find_own_git_folder(worktree)?;
    refuse_git_folder_escapes(&worktree.clone_git_folder)?;
    let mut environment = guard;
    environment
        .extend(name_git_folders(&git_folder, &worktree.clone_git_folder));
    environment.insert(
        WORKING_FOLDER_VARIABLE.to_owned(),
        worktree.folder.display().to_string(),
    );

    let mut own_arguments = Vec::new();
    for argument in arguments {
        own_arguments.push((*argument).to_owned());
    }
    Ok(CommandSpecification {
        program: GIT_PROGRAM.to_owned(),
        arguments: own_arguments,
        environment,
        working_directory: Some(worktree.folder.clone()),
    })
}

async fn finish_git(
    mut git: Command,
    arguments: &[&str],
) -> Result<Vec<u8>, GitError> {
    let output = git.output().await.map_err(GitError::Start)?;
    take_written_bytes(output, arguments)
}

async fn feed_git(mut git: Command, input: &str) -> io::Result<Output> {
    let mut running = git
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut git_input =
        running.stdin.take().ok_or(io::ErrorKind::BrokenPipe)?;
    let feeding = git_input.write_all(input.as_bytes()).await;
    drop(git_input);

    let output = running.wait_with_output().await?;
    if output.status.success() {
        feeding?;
    }
    Ok(output)
}

fn take_written_bytes(
    output: Output,
    arguments: &[&str],
) -> Result<Vec<u8>, GitError> {
    if !output.status.success() {
        let says_no_error = output.stderr.is_empty();
        let problem = if says_no_error {
            &output.stdout
        } else {
            &output.stderr
        };
        return Err(GitError::Failed {
            arguments: arguments.join(ARGUMENT_SEPARATOR),
            output: String::from_utf8_lossy(problem).trim().to_string(),
        });
    }
    Ok(output.stdout)
}
