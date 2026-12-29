use orchestration_node::node_error::NodeError;
use proptest::prelude::*;

pub const NOT_ACTIVE_STATUS: u16 = 421;

pub fn server_error() -> impl Strategy<Value = NodeError> {
    (500_u16..600).prop_map(|status| NodeError::ServerRejected {
        status,
        message: "the server broke".to_owned(),
    })
}

pub fn refused_request() -> impl Strategy<Value = NodeError> {
    (400_u16..500)
        .prop_filter("not the backup answer", |status| {
            *status != NOT_ACTIVE_STATUS
        })
        .prop_map(|status| NodeError::ServerRejected {
            status,
            message: "the request was refused".to_owned(),
        })
}
