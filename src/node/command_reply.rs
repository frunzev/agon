use orchestration_api::accounts::PAIR_AGAIN_REFUSAL;
use serde::Serialize;
use serde_json::{Value, json};

use crate::node_error::NodeError;

const NO_ACCOUNT_KIND: &str = "no_account";
const OTHER_DEVICE_KIND: &str = "other_device";
const PAIR_AGAIN_KIND: &str = "pair_again";
const SERVER_UNREACHABLE_KIND: &str = "server_unreachable";
const FORBIDDEN_STATUS: u16 = 403;

#[must_use]
pub fn render_success_reply(success: &Value) -> String {
    json!({ "ok": success }).to_string()
}

#[must_use]
pub fn render_error_reply(message: &str) -> String {
    json!({ "error": message }).to_string()
}

#[must_use]
pub fn render_node_error_reply(error: &NodeError) -> String {
    let message = error.to_string();
    match name_error_kind(error) {
        Some(kind) => {
            json!({ "error": message, "error_kind": kind }).to_string()
        }
        None => render_error_reply(&message),
    }
}

#[must_use]
pub fn render_reply(outcome: &Result<Value, NodeError>) -> String {
    match outcome {
        Ok(success) => render_success_reply(success),
        Err(error) => render_node_error_reply(error),
    }
}

fn name_error_kind(error: &NodeError) -> Option<&'static str> {
    match error {
        NodeError::NoAccount => Some(NO_ACCOUNT_KIND),
        NodeError::OtherDeviceData => Some(OTHER_DEVICE_KIND),
        NodeError::NotLetIn => Some(PAIR_AGAIN_KIND),
        NodeError::ServerRejected {
            status: FORBIDDEN_STATUS,
            message,
        } if message == PAIR_AGAIN_REFUSAL => Some(PAIR_AGAIN_KIND),
        NodeError::ServerUnreachable(_) => Some(SERVER_UNREACHABLE_KIND),
        _ => None,
    }
}

pub fn encode_reply<View: Serialize>(view: &View) -> Result<Value, NodeError> {
    Ok(serde_json::to_value(view)?)
}
