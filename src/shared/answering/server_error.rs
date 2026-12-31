use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use thiserror::Error;

use crate::encryption::SecurityError;
use crate::refusals::{InputProblem, Refusal};
use crate::wire::ApiErrorBody;

#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum ServerError {
    #[error("{0}")]
    Unauthenticated(&'static str),
    #[error("{0}")]
    Forbidden(&'static str),
    #[error("{0} was not found")]
    NotFound(&'static str),
    #[error("{0}")]
    Conflict(String),
    #[error("{0}")]
    Invalid(String),
    #[error("the server could not keep its state: {0}")]
    Storage(String),
    #[error("the server's saved data is damaged: {0}")]
    DamagedSavedData(String),
    #[error("{0}")]
    Internal(&'static str),
    #[error(transparent)]
    Security(#[from] SecurityError),
    #[error("this app server is a backup")]
    NotActive,
    #[error("a workspace has a new key, so read the account again")]
    UnreadWorkspaceKey,
    #[error(
        "this device sent too many requests, so the app server answers it \
         again in a few minutes"
    )]
    TooManyRequests,
    #[error("the answer names none of the choices: {}", .0.join(", "))]
    UnmatchedAnswer(Vec<String>),
}

impl ServerError {
    fn status(&self) -> StatusCode {
        match self {
            Self::Unauthenticated(_) => StatusCode::UNAUTHORIZED,
            Self::Forbidden(_) => StatusCode::FORBIDDEN,
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::Conflict(_) => StatusCode::CONFLICT,
            Self::Invalid(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::NotActive => StatusCode::MISDIRECTED_REQUEST,
            Self::UnreadWorkspaceKey => StatusCode::PRECONDITION_REQUIRED,
            Self::TooManyRequests => StatusCode::TOO_MANY_REQUESTS,
            Self::UnmatchedAnswer(_) => StatusCode::BAD_REQUEST,
            Self::Storage(_)
            | Self::DamagedSavedData(_)
            | Self::Internal(_)
            | Self::Security(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

impl IntoResponse for ServerError {
    fn into_response(self) -> Response {
        let status = self.status();
        let choices = match &self {
            Self::UnmatchedAnswer(choices) => choices.clone(),
            _ => Vec::new(),
        };
        let error_body = ApiErrorBody {
            message: self.to_string(),
            choices,
        };
        (status, Json(error_body)).into_response()
    }
}

impl<Problem: InputProblem> From<Problem> for ServerError {
    fn from(problem: Problem) -> Self {
        problem.refusal().into()
    }
}

impl From<Refusal> for ServerError {
    fn from(refusal: Refusal) -> Self {
        match refusal {
            Refusal::NotFound(what) => Self::NotFound(what),
            Refusal::Forbidden(reason) => Self::Forbidden(reason),
            Refusal::Conflict(reason) => Self::Conflict(reason),
            Refusal::Invalid(reason) => Self::Invalid(reason),
            Refusal::UnreadWorkspaceKey => Self::UnreadWorkspaceKey,
        }
    }
}
