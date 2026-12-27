use std::time::Duration;

use chrono::Utc;
use orchestration_api::routes::{
    BODY_HASH_HEADER, DEVICE_HEADER, NONCE_HEADER, SIGNATURE_HEADER,
    TIMESTAMP_HEADER,
};
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::request_signing::{RequestReceiver, sign_request};
use reqwest::Method;
use serde::Serialize;

use crate::node_error::NodeError;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
const CONTENT_TYPE_HEADER: &str = "content-type";
const JSON_CONTENT_TYPE: &str = "application/json";
const SEALED_CONTENT_TYPE: &str = "application/octet-stream";

pub(super) type RequestHeader = (&'static str, String);

#[derive(Clone, Debug)]
pub(super) struct OutgoingRequest {
    pub(super) method: Method,
    pub(super) path: String,
    pub(super) headers: Vec<RequestHeader>,
    pub(super) body: Vec<u8>,
    pub(super) timeout: Duration,
}

impl OutgoingRequest {
    pub(super) fn without_body(method: Method, path: &str) -> Self {
        Self {
            method,
            path: path.to_owned(),
            headers: vec![json_content_type()],
            body: Vec::new(),
            timeout: REQUEST_TIMEOUT,
        }
    }

    pub(super) fn with_json_body<Body: Serialize>(
        method: Method,
        path: &str,
        body: &Body,
    ) -> Result<Self, NodeError> {
        Ok(Self {
            method,
            path: path.to_owned(),
            headers: vec![json_content_type()],
            body: serde_json::to_vec(body)?,
            timeout: REQUEST_TIMEOUT,
        })
    }

    pub(super) fn with_sealed_body(
        method: Method,
        path: &str,
        sealed_body: Vec<u8>,
    ) -> Self {
        Self {
            method,
            path: path.to_owned(),
            headers: vec![(
                CONTENT_TYPE_HEADER,
                SEALED_CONTENT_TYPE.to_owned(),
            )],
            body: sealed_body,
            timeout: REQUEST_TIMEOUT,
        }
    }

    pub(super) fn waiting_up_to(self, timeout: Duration) -> Self {
        Self { timeout, ..self }
    }

    pub(super) fn signed_for(
        mut self,
        receiver: &RequestReceiver,
        identity: &DeviceIdentity,
    ) -> Result<Self, NodeError> {
        let signed = sign_request(
            identity,
            receiver,
            self.method.as_str(),
            &self.path,
            Utc::now(),
            &self.body,
        );
        let header_values = signed?.to_header_values();
        self.headers.extend([
            (DEVICE_HEADER, header_values.device_id),
            (TIMESTAMP_HEADER, header_values.timestamp),
            (NONCE_HEADER, header_values.nonce),
            (BODY_HASH_HEADER, header_values.body_hash),
            (SIGNATURE_HEADER, header_values.signature),
        ]);
        Ok(self)
    }
}

fn json_content_type() -> RequestHeader {
    (CONTENT_TYPE_HEADER, JSON_CONTENT_TYPE.to_owned())
}
