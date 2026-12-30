use std::path::Path;

use agon_shared::git::{
    ARGUMENT_SEPARATOR, CloneWorktree, GitEnvironment, GitError, REMOTE_NAME,
    describe_git, finish_git, guard_git, guard_git_push, prepare_git,
};
use agon_shared::processes::{ProcessExit, run_to_its_end};

const PUSH_COMMAND: &str = "push";
const HOOKS_QUESTION: [&str; 3] = ["rev-parse", "--git-path", "hooks"];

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
