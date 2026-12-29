use agon_shared::answering::ServerError;
use orchestration_core::server_group::ServerTerm;
use reqwest::StatusCode;

use crate::node_error::NodeError;

impl From<ServerError> for NodeError {
    fn from(problem: ServerError) -> Self {
        Self::HostedServerFailed(problem.to_string())
    }
}

pub(super) fn remember_term(
    known_term: &mut Option<ServerTerm>,
    seen: Option<&ServerTerm>,
) {
    let higher_term = seen.filter(|seen| {
        known_term.as_ref().is_none_or(|known| seen.outranks(known))
    });
    if let Some(higher_term) = higher_term {
        *known_term = Some(higher_term.clone());
    }
}

pub(super) fn is_refusal(problem: &NodeError) -> bool {
    problem.is_rejected_with(StatusCode::FORBIDDEN)
}

pub(super) fn is_silence(problem: &NodeError) -> bool {
    problem.is_rejected_with(StatusCode::MISDIRECTED_REQUEST)
        || matches!(problem, NodeError::ServerUnreachable(_))
}
