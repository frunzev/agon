use axum::Router;
use axum::routing::{get, post};

use super::accounts::{create_account, show_account};
use super::pairing_endings::{cancel_pairing, reject_pairing};
use super::pairing_exchange::{
    commit_pairing, receive_joiner_nonce, reveal_approver_nonce, withdraw_join,
};
use super::pairing_joins::{join_pairing, show_join_status};
use super::pairing_sessions::{
    approve_pairing, show_pairing_request, start_pairing,
};
use crate::devices::shared::{
    ACCOUNTS, PAIRING_APPROVE, PAIRING_APPROVER_NONCE, PAIRING_CANCEL,
    PAIRING_COMMITMENT, PAIRING_JOIN, PAIRING_JOIN_STATUS,
    PAIRING_JOINER_NONCE, PAIRING_REJECT, PAIRING_SESSION, PAIRING_SESSIONS,
    SharedServer,
};

pub fn answer_requests() -> Router<SharedServer> {
    Router::new()
        .route(ACCOUNTS, post(create_account).get(show_account))
        .route(PAIRING_SESSIONS, post(start_pairing))
        .route(PAIRING_SESSION, get(show_pairing_request))
        .route(PAIRING_APPROVE, post(approve_pairing))
        .route(PAIRING_REJECT, post(reject_pairing))
        .route(PAIRING_CANCEL, post(cancel_pairing))
        .route(PAIRING_COMMITMENT, post(commit_pairing))
        .route(PAIRING_APPROVER_NONCE, post(reveal_approver_nonce))
        .route(PAIRING_JOIN, post(join_pairing))
        .route(
            PAIRING_JOIN_STATUS,
            get(show_join_status).delete(withdraw_join),
        )
        .route(PAIRING_JOINER_NONCE, post(receive_joiner_nonce))
}
