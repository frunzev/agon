use orchestration_core::identifiers::{RunId, SkillId};
use orchestration_hub::held_work::UnreadableClone;
use orchestration_hub::keep_awake::KeepAwakeError;
use orchestration_hub::worktrees::WorktreeError;
use tokio::task::JoinError;
use tracing::warn;

use crate::git_command::GitError;
use crate::leftover_cleanup::LeftoverError;
use crate::runner_server::ServerError;
use crate::unfinished_work::UnfinishedWorkError;

pub(crate) fn log_unfinished_work_failure(
    run_id: RunId,
    problem: &dyn std::error::Error,
) {
    warn!(run = %run_id.0, %problem, "could not save the unfinished work");
}

pub(crate) fn log_unjoined_work(run_id: RunId, problem: &UnfinishedWorkError) {
    warn!(run = %run_id.0, %problem, "kept the saved work beside the folder");
}

pub(crate) fn log_heartbeat_failure(problem: &ServerError) {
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

pub(crate) fn log_user_message_check_failure(
    run_id: RunId,
    problem: &ServerError,
) {
    warn!(run = %run_id.0, %problem, "could not check for new messages");
}

pub(crate) fn log_report_failure(run_id: RunId, problem: &ServerError) {
    warn!(run = %run_id.0, %problem, "could not report the run result");
}

pub(crate) fn log_network_removal_failure(problem: &std::io::Error) {
    warn!(%problem, "could not remove the network of an ended run");
}

pub(crate) fn log_network_claim_removal_failure(problem: &std::io::Error) {
    warn!(%problem, "could not remove the lock of a run's network");
}

pub(crate) fn log_run_task_failure(problem: &JoinError) {
    warn!(%problem, "a run stopped unexpectedly");
}

pub(crate) fn log_sleep_prevention_unavailable(problem: &KeepAwakeError) {
    warn!(%problem, "the run goes on without keeping the computer awake");
}

pub(crate) fn log_leftover_listing_failure(problem: &LeftoverError) {
    warn!(%problem, "could not list the work kept on this runner");
}

pub(crate) fn log_unreadable_clone(clone: &UnreadableClone) {
    warn!(
        clone = %clone.cached_clone.display(),
        problem = %clone.reason,
        "could not list the work kept in a cached repository"
    );
}

pub(crate) fn log_leftover_removal_failure(problem: &LeftoverError) {
    warn!(%problem, "could not remove the work of deleted items");
}

pub(crate) fn log_task_folder_removal_failure(problem: &WorktreeError) {
    warn!(%problem, "could not remove the folder of a finished draft");
}

pub(crate) fn log_file_comparison_failure(problem: &GitError) {
    warn!(%problem, "could not compare the versions of a changed file");
}

pub(crate) fn log_skill_proposal_failure(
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
