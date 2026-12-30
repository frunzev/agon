use std::fmt::Display;

use super::node_error::NodeError;

pub const BACKUP_CLEANUP_FAILURE: &str =
    "the unfinished app server backup was not removed";
pub const BACKUP_CHOICE_FAILURE: &str =
    "the app server backup did not follow the choice of the account";
pub const CALLERS_NOT_KNOWN_FAILURE: &str =
    "the app server could not learn which devices may call it";
pub const FILES_NOT_COPIED_FAILURE: &str =
    "the app server backup could not copy the files sent in chats";
pub const NOT_ANNOUNCED_FAILURE: &str =
    "the app server could not be announced on the local network";
pub const WRITE_STOPPING_FAILURE: &str =
    "the stopped app server could not refuse writes";

pub fn log_keeper_problem(problem: &NodeError) {
    eprintln!("the app server group keeper hit a problem: {problem}");
}

pub fn log_failure<Success, Problem: Display>(
    failure: &str,
    outcome: Result<Success, Problem>,
) {
    if let Err(problem) = outcome {
        eprintln!("{}", describe_failure(failure, &problem));
    }
}

#[must_use]
pub fn describe_failure(failure: &str, problem: &impl Display) -> String {
    format!("{failure}: {problem}")
}
