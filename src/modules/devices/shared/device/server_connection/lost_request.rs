use crate::devices::shared::NodeError;

const UNKNOWN_OUTCOME: &str =
    "it may have done this already, but its answer got lost";

#[derive(Debug)]
pub(super) enum LostRequest {
    NeverSent(NodeError),
    MaybeDone(NodeError),
}

impl LostRequest {
    pub(super) fn may_ask_next_server(&self, is_repeatable: bool) -> bool {
        match self {
            Self::NeverSent(problem) => is_out_of_reach(problem),
            Self::MaybeDone(problem) => {
                is_repeatable && is_out_of_reach(problem)
            }
        }
    }

    pub(super) fn describe(self, is_repeatable: bool) -> NodeError {
        match self {
            Self::MaybeDone(NodeError::ServerUnreachable(_))
                if !is_repeatable =>
            {
                NodeError::ServerUnreachable(UNKNOWN_OUTCOME.to_owned())
            }
            Self::NeverSent(problem) | Self::MaybeDone(problem) => problem,
        }
    }
}

fn is_out_of_reach(problem: &NodeError) -> bool {
    matches!(
        problem,
        NodeError::ServerUnreachable(_) | NodeError::OutsideOwnNetwork
    )
}
