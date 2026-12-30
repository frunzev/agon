use std::sync::Arc;
use std::time::Duration;

use agon_shared::encryption::{DeviceIdentity, RequestReceiver, sign_request};
use agon_shared::wire::{
    BODY_HASH_HEADER, DEVICE_HEADER, KEY_REVISION_HEADER, NONCE_HEADER,
    SIGNATURE_HEADER, TIMESTAMP_HEADER,
};
use chrono::Utc;
use reqwest::Method;
use serde::Serialize;

use crate::devices::shared::NodeError;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
const CONTENT_TYPE_HEADER: &str = "content-type";
const JSON_CONTENT_TYPE: &str = "application/json";
const SEALED_CONTENT_TYPE: &str = "application/octet-stream";

pub type RequestHeader = (&'static str, String);

#[derive(Clone, Debug)]
pub struct OutgoingRequest {
    pub(crate) method: Method,
    pub(crate) path: String,
    pub(super) headers: Vec<RequestHeader>,
    pub(super) body: Vec<u8>,
    pub(super) timeout: Duration,
    pub(super) is_repeatable: bool,
    signer: Option<Arc<DeviceIdentity>>,
}

impl OutgoingRequest {
    pub(crate) fn without_body(method: Method, path: &str) -> Self {
        Self {
            is_repeatable: method != Method::POST,
            method,
            path: path.to_owned(),
            headers: vec![json_content_type()],
            body: Vec::new(),
            timeout: REQUEST_TIMEOUT,
            signer: None,
        }
    }

    pub(super) fn with_json_body<Body: Serialize>(
        method: Method,
        path: &str,
        body: &Body,
    ) -> Result<Self, NodeError> {
        Ok(Self {
            is_repeatable: method != Method::POST,
            method,
            path: path.to_owned(),
            headers: vec![json_content_type()],
            body: serde_json::to_vec(body)?,
            timeout: REQUEST_TIMEOUT,
            signer: None,
        })
    }

    pub(crate) fn with_sealed_body(
        method: Method,
        path: &str,
        sealed_body: Vec<u8>,
    ) -> Self {
        Self {
            is_repeatable: method != Method::POST,
            method,
            path: path.to_owned(),
            headers: vec![(
                CONTENT_TYPE_HEADER,
                SEALED_CONTENT_TYPE.to_owned(),
            )],
            body: sealed_body,
            timeout: REQUEST_TIMEOUT,
            signer: None,
        }
    }

    pub(crate) fn waiting_up_to(self, timeout: Duration) -> Self {
        Self { timeout, ..self }
    }

    pub(super) fn repeatable_when(self, is_repeatable: bool) -> Self {
        Self {
            is_repeatable,
            ..self
        }
    }

    pub(super) fn stating_keys(mut self, key_revision: u64) -> Self {
        let header = (KEY_REVISION_HEADER, key_revision.to_string());
        self.headers.push(header);
        self
    }

    pub(super) fn signed_by(self, signer: &Arc<DeviceIdentity>) -> Self {
        Self {
            signer: Some(Arc::clone(signer)),
            ..self
        }
    }

    pub(super) fn sign_for(
        mut self,
        receiver: &RequestReceiver,
    ) -> Result<Self, NodeError> {
        let Some(signer) = &self.signer else {
            return Ok(self);
        };
        let signature = sign_request(
            signer,
            receiver,
            self.method.as_str(),
            &self.path,
            Utc::now(),
            &self.body,
        );
        let header_values = signature?.to_header_values();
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
