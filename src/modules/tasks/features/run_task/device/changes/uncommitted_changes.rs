use agon_shared::git::{CloneWorktree, GitError, locate_live_index, run_git};
use agon_shared::policies::ProtectedFiles;

use super::change_staging::{list_new_files, stage_changes_except};
use crate::agents::{AgentKind, describe_agent_kind};
use crate::projects::HiddenFiles;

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
    protected_files: &ProtectedFiles,
) -> Result<Vec<String>, GitError> {
    let live_index = locate_live_index(worktree)?;
    let folder_name = worktree.folder.file_name().unwrap_or_default();
    let hidden_files = HiddenFiles::of_clone(
        &folder_name.to_string_lossy(),
        protected_files.clone(),
    );
    let mut left_out = list_new_files(worktree, &live_index).await?;
    left_out.retain(|name| hidden_files.hides(&String::from_utf8_lossy(name)));
    let told = left_out
        .iter()
        .map(|name| String::from_utf8_lossy(name).into_owned())
        .collect();
    stage_changes_except(worktree, &live_index, left_out).await?;

    let staged_files =
        run_git(worktree, &["diff", "--cached", "--name-only"]).await?;
    if staged_files.is_empty() {
        return Ok(told);
    }

    let committing =
        ["commit", "--quiet", "--no-verify", "--message", subject];
    run_git_as_committer(worktree, &committing).await?;
    Ok(told)
}

#[must_use]
pub fn describe_uncommitted_file(path: &str) -> String {
    format!(
        "Left {path} out of the commit: it is on the list of files agents \
         can't read"
    )
}

pub async fn run_git_as_committer(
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
