use orchestration_core::agent_kind_label::describe_agent_kind;
use orchestration_core::workflow::AgentKind;
use orchestration_hub::clone_worktrees::CloneWorktree;

use crate::change_staging::stage_changes;
use crate::git_command::{GitError, locate_live_index, run_git};

pub const COMMITTER_NAME: &str = "Agon Runner";
pub const COMMITTER_EMAIL: &str = "runner@agents-orchestration.invalid";

const CONFIGURATION_OPTION: &str = "-c";
const SIGNING_DISABLED_SETTING: &str = "commit.gpgsign=false";
const STEP_SUBJECT_SEPARATOR: &str = "; ";

#[must_use]
pub fn compose_change_commit_subject(
    step_name: &str,
    agent: AgentKind,
) -> String {
    let agent_name = describe_agent_kind(agent);
    format!("{step_name}: changes from {agent_name}")
}

#[must_use]
pub fn combine_change_commit_subjects(step_subjects: &[String]) -> String {
    step_subjects.join(STEP_SUBJECT_SEPARATOR)
}

pub async fn commit_uncommitted_changes(
    worktree: &CloneWorktree,
    subject: &str,
) -> Result<(), GitError> {
    let live_index = locate_live_index(worktree)?;
    stage_changes(worktree, &live_index).await?;

    let staged_files =
        run_git(worktree, &["diff", "--cached", "--name-only"]).await?;
    if staged_files.is_empty() {
        return Ok(());
    }

    let committing =
        ["commit", "--quiet", "--no-verify", "--message", subject];
    run_git_as_committer(worktree, &committing).await?;
    Ok(())
}

pub(crate) async fn run_git_as_committer(
    worktree: &CloneWorktree,
    arguments: &[&str],
) -> Result<String, GitError> {
    let name_setting = format!("user.name={COMMITTER_NAME}");
    let email_setting = format!("user.email={COMMITTER_EMAIL}");
    let mut named_arguments = vec![
        CONFIGURATION_OPTION,
        &name_setting,
        CONFIGURATION_OPTION,
        &email_setting,
        CONFIGURATION_OPTION,
        SIGNING_DISABLED_SETTING,
    ];
    named_arguments.extend(arguments);
    run_git(worktree, &named_arguments).await
}
