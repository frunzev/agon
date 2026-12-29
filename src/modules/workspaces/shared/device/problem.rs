use std::error::Error;

use agon_shared::encryption::SecurityError;
use agon_shared::ids::WorkspaceId;
use agon_shared::names::NameProblem;
use thiserror::Error;

pub const CHANGED_MEANWHILE_STATUS: u16 = 409;
const UNREAD_KEY_STATUS: u16 = 428;

#[derive(Clone, Copy, Debug, Error, PartialEq, Eq)]
#[error("the sealed text cannot be opened with any workspace key")]
pub struct UnreadableSealedText;

#[derive(Clone, Copy, Debug, Error, PartialEq, Eq)]
pub enum WorkspaceKeyProblem {
    #[error("a workspace has a new key, so try again in a moment")]
    Outdated,
    #[error(
        "the device was taken out, but the workspace key could not be \
         changed yet, so it may still read new content; Agon tries again by \
         itself"
    )]
    NotReplaced,
}

#[derive(Debug, Error)]
pub enum DeviceProblem {
    #[error(transparent)]
    Security(#[from] SecurityError),
    #[error(transparent)]
    Name(#[from] NameProblem),
    #[error(transparent)]
    WorkspaceKey(#[from] WorkspaceKeyProblem),
    #[error("this device holds no key for workspace {}", .0.0)]
    MissingWorkspaceKey(WorkspaceId),
    #[error("{kind} {identifier} was not found")]
    NotFound {
        kind: &'static str,
        identifier: String,
    },
    #[error("the app server answered {status}: {message}")]
    ServerRejected { status: u16, message: String },
    #[error("the app server sent an unexpected answer: {0}")]
    UnreadableAnswer(serde_json::Error),
    #[error("could not encode or decode JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("{0:?} cannot be used inside a route")]
    InvalidRouteValue(String),
    #[error(transparent)]
    Elsewhere(#[from] Box<dyn Error + Send + Sync>),
}

impl DeviceProblem {
    #[must_use]
    pub fn is_rejected_with(&self, expected: u16) -> bool {
        matches!(
            self,
            Self::ServerRejected { status, .. } if *status == expected
        )
    }

    #[must_use]
    pub fn needs_current_keys(&self) -> bool {
        let is_outdated =
            matches!(self, Self::WorkspaceKey(WorkspaceKeyProblem::Outdated));
        is_outdated || self.is_rejected_with(UNREAD_KEY_STATUS)
    }
}
