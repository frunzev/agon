use std::time::Duration;

use orchestration_hub::worktrees::WorktreeOrigin;
use tokio::time::sleep;

use crate::git_command::{GitError, run_git};
use crate::run_workspace::RepositoryCheckout;

const GIT_FILE_TIME_STEP: Duration = Duration::from_secs(1);
const INDEX_REFRESHING: [&str; 4] =
    ["update-index", "-q", "--refresh", "--force-write-index"];

pub(crate) async fn settle_new_checkouts(
    checkouts: &[RepositoryCheckout],
) -> Result<(), GitError> {
    let new_checkouts: Vec<&RepositoryCheckout> = checkouts
        .iter()
        .filter(|checkout| checkout.origin == WorktreeOrigin::Created)
        .collect();
    if new_checkouts.is_empty() {
        return Ok(());
    }

    sleep(GIT_FILE_TIME_STEP).await;
    for checkout in new_checkouts {
        run_git(&checkout.worktree, &INDEX_REFRESHING).await?;
    }
    Ok(())
}
