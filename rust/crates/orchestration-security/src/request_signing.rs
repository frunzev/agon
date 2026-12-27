use std::time::Duration;

use chrono::{DateTime, SecondsFormat, TimeDelta, Utc};
use orchestration_core::identifiers::DeviceId;
use orchestration_core::peer_address::ENDPOINT_PUBLIC_KEY_LENGTH;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::canonical_message::{encode_canonical_message, encode_timestamp};
use crate::error::SecurityError;
use crate::identity::{DeviceIdentity, device_id_for, verify_signature};
use crate::random_source::random_bytes;

pub const REQUEST_NONCE_LENGTH: usize = 16;
const BODY_HASH_LENGTH: usize = 32;
pub const REQUEST_TIMESTAMP_WINDOW: TimeDelta = TimeDelta::minutes(5);
const REQUEST_DOMAIN: &str = "orchestration-http-request-v4";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequestSignature {
    pub device_id: DeviceId,
    pub timestamp: DateTime<Utc>,
    pub nonce: RequestNonce,
    pub body_hash: BodyHash,
    pub signature: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestHeaderValues {
    pub device_id: String,
    pub timestamp: String,
    pub nonce: String,
    pub body_hash: String,
    pub signature: String,
}

pub type RequestNonce = [u8; REQUEST_NONCE_LENGTH];
pub type BodyHash = [u8; BODY_HASH_LENGTH];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequestReceiver {
    WebServer,
    PeerServer([u8; ENDPOINT_PUBLIC_KEY_LENGTH]),
}

impl RequestReceiver {
    fn as_bytes(&self) -> &[u8] {
        match self {
            Self::WebServer => &[],
            Self::PeerServer(endpoint_public_key) => endpoint_public_key,
        }
    }
}

impl RequestSignature {
    #[must_use]
    pub fn covers_body(&self, body: &[u8]) -> bool {
        self.body_hash == hash_body(body)
    }

    #[must_use]
    pub fn lifetime_left(&self, now: DateTime<Utc>) -> Duration {
        let last_valid_time = self.timestamp + REQUEST_TIMESTAMP_WINDOW;
        (last_valid_time - now).to_std().unwrap_or_default()
    }

    #[must_use]
    pub fn to_header_values(&self) -> RequestHeaderValues {
        RequestHeaderValues {
            device_id: self.device_id.0.clone(),
            timestamp: self
                .timestamp
                .to_rfc3339_opts(SecondsFormat::Nanos, true),
            nonce: hex::encode(self.nonce),
            body_hash: hex::encode(self.body_hash),
            signature: hex::encode(&self.signature),
        }
    }

    pub fn from_header_values(
        header_values: &RequestHeaderValues,
    ) -> Result<Self, SecurityError> {
        let timestamp = DateTime::parse_from_rfc3339(&header_values.timestamp)
            .map_err(|_| SecurityError::MalformedRequestHeader)?;
        let signature = hex::decode(&header_values.signature)
            .map_err(|_| SecurityError::MalformedRequestHeader)?;

        Ok(Self {
            device_id: DeviceId(header_values.device_id.clone()),
            timestamp: timestamp.with_timezone(&Utc),
            nonce: decode_bytes(&header_values.nonce)?,
            body_hash: decode_bytes(&header_values.body_hash)?,
            signature,
        })
    }
}

fn decode_bytes<const LENGTH: usize>(
    header_text: &str,
) -> Result<[u8; LENGTH], SecurityError> {
    let mut bytes = [0; LENGTH];
    hex::decode_to_slice(header_text, &mut bytes)
        .map_err(|_| SecurityError::MalformedRequestHeader)?;
    Ok(bytes)
}

fn hash_body(body: &[u8]) -> BodyHash {
    Sha256::digest(body).into()
}

pub fn sign_request(
    identity: &DeviceIdentity,
    receiver: &RequestReceiver,
    method: &str,
    path: &str,
    timestamp: DateTime<Utc>,
    body: &[u8],
) -> Result<RequestSignature, SecurityError> {
    let nonce = *random_bytes::<REQUEST_NONCE_LENGTH>()?;
    let body_hash = hash_body(body);
    let content = RequestContent {
        receiver,
        method,
        path,
        timestamp,
        nonce: &nonce,
        body_hash: &body_hash,
    };
    let message = encode_request(&content);

    Ok(RequestSignature {
        device_id: identity.device_id(),
        timestamp,
        nonce,
        body_hash,
        signature: identity.sign(&message),
    })
}

pub fn verify_request(
    request_signature: &RequestSignature,
    signer_key: &[u8],
    receiver: &RequestReceiver,
    method: &str,
    path: &str,
    now: DateTime<Utc>,
) -> Result<(), SecurityError> {
    if device_id_for(signer_key) != request_signature.device_id {
        return Err(SecurityError::SignerMismatch);
    }

    let clock_distance =
        now.signed_duration_since(request_signature.timestamp).abs();
    if clock_distance > REQUEST_TIMESTAMP_WINDOW {
        return Err(SecurityError::RequestTimestampOutsideWindow);
    }

    let content = RequestContent {
        receiver,
        method,
        path,
        timestamp: request_signature.timestamp,
        nonce: &request_signature.nonce,
        body_hash: &request_signature.body_hash,
    };
    let message = encode_request(&content);
    verify_signature(signer_key, &message, &request_signature.signature)
}

struct RequestContent<'request> {
    receiver: &'request RequestReceiver,
    method: &'request str,
    path: &'request str,
    timestamp: DateTime<Utc>,
    nonce: &'request RequestNonce,
    body_hash: &'request BodyHash,
}

fn encode_request(content: &RequestContent<'_>) -> Vec<u8> {
    let encoded_timestamp = encode_timestamp(content.timestamp);
    encode_canonical_message(
        REQUEST_DOMAIN,
        &[
            content.receiver.as_bytes(),
            content.method.as_bytes(),
            content.path.as_bytes(),
            &encoded_timestamp,
            content.nonce,
            content.body_hash,
        ],
    )
}
