use std::path::Path;

use agon_shared::git::{
    ARGUMENT_SEPARATOR, CloneWorktree, GitEnvironment, GitError, REMOTE_NAME,
    describe_git, finish_git, guard_git, guard_git_push, prepare_git, run_git,
};
use agon_shared::processes::{ProcessExit, run_to_its_end};

const PUSH_COMMAND: &str = "push";
const ADDRESS_QUESTION: [&str; 3] = ["remote", "get-url", REMOTE_NAME];
const UPDATE_OPEN_BRANCH: &str = "--receive-pack=\
    git -c receive.denyCurrentBranch=updateInstead receive-pack";
const OPEN_EDITS_SIGNS: [&str; 3] = [
    "Up-to-date check failed",
    "Working directory has ",
    "Could not update working tree",
];
const HOOKS_QUESTION: [&str; 3] = ["rev-parse", "--git-path", "hooks"];

pub(crate) async fn push_to_origin(
    worktree: &CloneWorktree,
    refspec: &str,
) -> Result<(), GitError> {
    let remote_address = run_git(worktree, &ADDRESS_QUESTION).await?;
    let is_folder = Path::new(remote_address.trim_end()).is_absolute();
    let mut arguments = vec![PUSH_COMMAND];
    if is_folder {
        arguments.push(UPDATE_OPEN_BRANCH);
    }
    arguments.extend([REMOTE_NAME, refspec]);
    let guard = guard_push(worktree).await?;
    let command = describe_git(worktree, guard, &arguments)?;
    let pushing = run_to_its_end(&command).await?;
    if pushing.exit == ProcessExit::Succeeded {
        return Ok(());
    }
    let has_open_edits = OPEN_EDITS_SIGNS
        .iter()
        .any(|sign| pushing.output.contains(sign));
    if is_folder && has_open_edits {
        return Err(GitError::OpenEditsInFolder(
            remote_address.trim_end().to_owned(),
        ));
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
