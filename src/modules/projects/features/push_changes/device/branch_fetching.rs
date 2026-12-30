use std::path::Path;
use std::time::Duration;

use agon_shared::git::{
    CloneLocks, GIT_DIRECTORY_NAME, GitFolderProblem,
    refuse_git_folder_escapes,
};
use agon_shared::processes::{
    CommandSpecification, ProcessExit, SupervisorError, run_with_input,
};
use thiserror::Error;
use tokio::time::sleep;

use crate::tasks::fetch_task_branch_command;

pub const BRANCH_FETCH_LIMIT: Duration = Duration::from_secs(120);

#[derive(Debug, Error)]
pub enum BranchFetchProblem {
    #[error("the step was stopped")]
    Stopped,
    #[error("git fetch took longer than {0:?}")]
    TooSlow(Duration),
    #[error("git fetch failed: {0}")]
    Failed(String),
    #[error(transparent)]
    GitFolder(#[from] GitFolderProblem),
    #[error(transparent)]
    Process(#[from] SupervisorError),
}

pub async fn fetch_task_branch(
    cached_clone: &Path,
    branch: &str,
    clone_locks: &CloneLocks,
    limit: Duration,
    stopped: impl Future<Output = ()>,
) -> Result<(), BranchFetchProblem> {
    let fetching = fetch_alone(cached_clone, branch, clone_locks);
    finish_in_time(fetching, limit, stopped).await
}

async fn fetch_alone(
    cached_clone: &Path,
    branch: &str,
    clone_locks: &CloneLocks,
) -> Result<(), BranchFetchProblem> {
    let clone_lock = clone_locks.lock_for(cached_clone);
    let _exclusive_clone_access = clone_lock.lock().await;
    refuse_git_folder_escapes(&cached_clone.join(GIT_DIRECTORY_NAME))?;

    let command = fetch_task_branch_command(cached_clone, branch);
    ask_git_server(&command, &[]).await?;
    Ok(())
}

pub(crate) async fn ask_git_server(
    command: &CommandSpecification,
    lines: &[String],
) -> Result<String, BranchFetchProblem> {
    let asking = run_with_input(command, lines).await?;
    if asking.exit == ProcessExit::Succeeded {
        return Ok(asking.output);
    }
    Err(BranchFetchProblem::Failed(asking.output))
}

pub(crate) async fn finish_in_time<Answer>(
    asking: impl Future<Output = Result<Answer, BranchFetchProblem>>,
    limit: Duration,
    stopped: impl Future<Output = ()>,
) -> Result<Answer, BranchFetchProblem> {
    tokio::select! {
        answer = asking => answer,
        () = sleep(limit) => Err(BranchFetchProblem::TooSlow(limit)),
        () = stopped => Err(BranchFetchProblem::Stopped),
    }
}
