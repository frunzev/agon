use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::{FromRequest, Request};
use axum::http::request::Parts;
use axum::http::uri::PathAndQuery;
use axum::http::{HeaderMap, Uri};
use chrono::{DateTime, Utc};

use super::server_desk::ServerDesk;
use super::server_error::ServerError;
use crate::encryption::{
    RequestHeaderValues, RequestReceiver, RequestSignature, verify_request,
};
use crate::ids::DeviceId;
use crate::wire::{
    BODY_HASH_HEADER, DEVICE_HEADER, NONCE_HEADER, SIGNATURE_HEADER,
    TIMESTAMP_HEADER,
};

const NOT_SIGNED: &str = "the request is not signed";
const WRONG_SIGNATURE: &str = "the request signature does not verify";
const FOREIGN_BODY: &str = "the request body is not the signed one";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthenticatedDevice {
    pub device_id: DeviceId,
    pub is_client: bool,
    pub is_runner: bool,
}

impl AuthenticatedDevice {
    pub fn require_client(&self) -> Result<(), ServerError> {
        if self.is_client {
            return Ok(());
        }
        Err(ServerError::Forbidden("only a client device can do this"))
    }

    pub fn require_runner(&self) -> Result<(), ServerError> {
        if self.is_runner {
            return Ok(());
        }
        Err(ServerError::Forbidden("only a runner device can do this"))
    }
}

#[derive(Debug)]
pub struct SignedRequest {
    pub caller: AuthenticatedDevice,
    pub signed_at: DateTime<Utc>,
    pub body: Bytes,
}

impl<Desk: ServerDesk> FromRequest<Arc<Desk>> for SignedRequest {
    type Rejection = ServerError;

    async fn from_request(
        request: Request,
        server: &Arc<Desk>,
    ) -> Result<Self, ServerError> {
        let (parts, body) = request.into_parts();
        let request_signature = read_request_signature(&parts.headers)?;
        let sender = &request_signature.device_id;
        let earlier = server.find_trusted_sender(sender)?;
        verify_request(
            &request_signature,
            &earlier.signing_public_key,
            read_receiver(&parts)?,
            parts.method.as_str(),
            read_signed_path(&parts.uri),
            server.now(),
        )
        .map_err(|_| ServerError::Unauthenticated(WRONG_SIGNATURE))?;

        let lifetime = request_signature.lifetime_left(server.now());
        let bodies = server.request_bodies();
        let body = bodies.read_signed(sender, body, lifetime).await?;
        if !request_signature.covers_body(&body) {
            return Err(ServerError::Unauthenticated(FOREIGN_BODY));
        }

        let current = server.find_trusted_sender(sender)?;
        server.admit_request(&request_signature, server.now())?;
        Ok(Self {
            caller: current.device,
            signed_at: request_signature.timestamp,
            body,
        })
    }
}

fn read_request_signature(
    headers: &HeaderMap,
) -> Result<RequestSignature, ServerError> {
    let header_values = RequestHeaderValues {
        device_id: read_header(headers, DEVICE_HEADER)?,
        timestamp: read_header(headers, TIMESTAMP_HEADER)?,
        nonce: read_header(headers, NONCE_HEADER)?,
        body_hash: read_header(headers, BODY_HASH_HEADER)?,
        signature: read_header(headers, SIGNATURE_HEADER)?,
    };
    RequestSignature::from_header_values(&header_values).map_err(|_| {
        ServerError::Unauthenticated("a signing header is malformed")
    })
}

fn read_header(
    headers: &HeaderMap,
    header_name: &str,
) -> Result<String, ServerError> {
    let header_value = headers
        .get(header_name)
        .ok_or(ServerError::Unauthenticated(NOT_SIGNED))?;
    let header_text = header_value
        .to_str()
        .map_err(|_| ServerError::Unauthenticated(NOT_SIGNED))?;
    Ok(header_text.to_owned())
}

fn read_receiver(parts: &Parts) -> Result<&RequestReceiver, ServerError> {
    let receiver = parts.extensions.get();
    receiver.ok_or(ServerError::Unauthenticated(WRONG_SIGNATURE))
}

fn read_signed_path(uri: &Uri) -> &str {
    uri.path_and_query()
        .map_or(uri.path(), PathAndQuery::as_str)
}
