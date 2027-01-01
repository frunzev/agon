use agon_shared::git::{GitError, WorktreeError};
use agon_shared::ids::{RunId, SkillId};
use tokio::task::JoinError;
use tracing::warn;

use super::keep_awake::KeepAwakeError;
use super::runner_server::ServerError;
use crate::tasks::features::run_task::{LeftoverError, UnfinishedWorkError};
use crate::tasks::shared::UnreadableClone;

pub fn log_unfinished_work_failure(
    run_id: RunId,
    problem: &dyn std::error::Error,
) {
    warn!(run = %run_id.0, %problem, "could not save the unfinished work");
}

pub fn log_unjoined_work(run_id: RunId, problem: &UnfinishedWorkError) {
    warn!(run = %run_id.0, %problem, "kept the saved work beside the folder");
}

pub fn log_heartbeat_failure(problem: &ServerError) {
    warn!(%problem, "could not send the runner heartbeat");
}

pub(crate) fn log_cache_listing_failure(problem: &std::io::Error) {
    warn!(%problem, "could not list the cached repositories");
}

pub(crate) fn log_claim_failure(problem: &ServerError) {
    warn!(%problem, "could not claim the next run");
}

pub(crate) fn log_cancellation_check_failure(
    run_id: RunId,
    problem: &ServerError,
) {
    warn!(run = %run_id.0, %problem, "could not check for cancellation");
}

pub fn log_user_message_check_failure(run_id: RunId, problem: &ServerError) {
    warn!(run = %run_id.0, %problem, "could not check for new messages");
}

pub(crate) fn log_report_failure(run_id: RunId, problem: &ServerError) {
    warn!(run = %run_id.0, %problem, "could not report the run result");
}

pub fn log_machine_removal_failure(problem: &std::io::Error) {
    warn!(%problem, "could not remove the sandbox of an ended run");
}

pub fn log_sandbox_copy_failure(problem: &dyn std::error::Error) {
    warn!(%problem, "could not bring the changes back from the sandbox");
}

pub fn log_login_not_renewed(problem: &std::io::Error) {
    warn!(%problem, "a login that changed during a run was not kept");
}

pub fn log_machine_claim_removal_failure(problem: &std::io::Error) {
    warn!(%problem, "could not remove the lock of a run's sandbox");
}

pub(crate) fn log_run_task_failure(problem: &JoinError) {
    warn!(%problem, "a run stopped unexpectedly");
}

pub(crate) fn log_sleep_prevention_unavailable(problem: &KeepAwakeError) {
    warn!(%problem, "the run goes on without keeping the computer awake");
}

pub fn log_leftover_listing_failure(problem: &LeftoverError) {
    warn!(%problem, "could not list the work kept on this runner");
}

pub fn log_unreadable_clone(clone: &UnreadableClone) {
    warn!(
        clone = %clone.cached_clone.display(),
        problem = %clone.reason,
        "could not list the work kept in a cached repository"
    );
}

pub fn log_leftover_removal_failure(problem: &LeftoverError) {
    warn!(%problem, "could not remove the work of deleted items");
}

pub fn log_task_folder_removal_failure(problem: &WorktreeError) {
    warn!(%problem, "could not remove the folder of a finished draft");
}

pub fn log_file_comparison_failure(problem: &GitError) {
    warn!(%problem, "could not compare the versions of a changed file");
}

pub fn log_skill_proposal_failure(
    run_id: RunId,
    skill_id: SkillId,
    problem: &ServerError,
) {
    warn!(
        run = %run_id.0,
        skill = %skill_id.0,
        %problem,
        "could not hand over the skill improvement"
    );
}
