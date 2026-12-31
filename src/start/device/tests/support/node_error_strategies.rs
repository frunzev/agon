use agon_modules::devices::NodeError;
use proptest::prelude::*;
use proptest::sample::select;

pub const NOT_ACTIVE_STATUS: u16 = 421;
const TOO_MANY_REQUESTS_STATUS: u16 = 429;
const TRY_AGAIN_STATUSES: [u16; 2] =
    [NOT_ACTIVE_STATUS, TOO_MANY_REQUESTS_STATUS];

pub fn server_error() -> impl Strategy<Value = NodeError> {
    (500_u16..600).prop_map(|status| NodeError::ServerRejected {
        status,
        message: "the server broke".to_owned(),
    })
}

pub fn try_again_answer() -> impl Strategy<Value = NodeError> {
    select(&TRY_AGAIN_STATUSES).prop_map(|status| NodeError::ServerRejected {
        status,
        message: "ask again later".to_owned(),
    })
}

pub fn refused_request() -> impl Strategy<Value = NodeError> {
    (400_u16..500)
        .prop_filter("an answer that asks to try again", |status| {
            !TRY_AGAIN_STATUSES.contains(status)
        })
        .prop_map(|status| NodeError::ServerRejected {
            status,
            message: "the request was refused".to_owned(),
        })
}
