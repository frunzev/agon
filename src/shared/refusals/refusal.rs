use thiserror::Error;

use super::input_problem::InputProblem;

#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum Refusal {
    #[error("{0} was not found")]
    NotFound(&'static str),
    #[error("{0}")]
    Forbidden(&'static str),
    #[error("{0}")]
    Conflict(String),
    #[error("{0}")]
    Invalid(String),
    #[error("a workspace has a new key, so read the account again")]
    UnreadWorkspaceKey,
}

impl<Problem: InputProblem> From<Problem> for Refusal {
    fn from(problem: Problem) -> Self {
        problem.refusal()
    }
}
