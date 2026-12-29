use hyper::StatusCode;

use crate::node_error::NodeError;

impl NodeError {
    pub(crate) fn is_rejected_with(&self, expected: StatusCode) -> bool {
        matches!(
            self,
            Self::ServerRejected { status, .. }
                if *status == expected.as_u16()
        )
    }
}
