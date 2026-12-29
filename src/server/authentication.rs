use axum::body::Bytes;
use axum::extract::{FromRequest, Request};
use axum::http::request::Parts;
use axum::http::uri::PathAndQuery;
use axum::http::{HeaderMap, Uri};
use chrono::{DateTime, Utc};
use orchestration_api::accounts::PAIR_AGAIN_REFUSAL;
use orchestration_api::routes::{
    BODY_HASH_HEADER, DEVICE_HEADER, NONCE_HEADER, SIGNATURE_HEADER,
    TIMESTAMP_HEADER,
};
use orchestration_core::device::{Device, DeviceRole};
use orchestration_core::identifiers::DeviceId;
use orchestration_security::request_signing::{
    RequestHeaderValues, RequestReceiver, RequestSignature, verify_request,
};

use crate::error::ServerError;
use crate::server::{Server, SharedServer};

const NOT_SIGNED: &str = "the request is not signed";
const WRONG_SIGNATURE: &str = "the request signature does not verify";
const FOREIGN_BODY: &str = "the request body is not the signed one";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthenticatedDevice {
    pub device_id: DeviceId,
    pub role: DeviceRole,
}

impl AuthenticatedDevice {
    pub fn is_client(&self) -> bool {
        matches!(self.role, DeviceRole::Client | DeviceRole::ClientAndRunner)
    }

    pub fn is_runner(&self) -> bool {
        matches!(self.role, DeviceRole::Runner | DeviceRole::ClientAndRunner)
    }

    pub fn require_client(&self) -> Result<(), ServerError> {
        if self.is_client() {
            return Ok(());
        }
        Err(ServerError::Forbidden("only a client device can do this"))
    }

    pub fn require_runner(&self) -> Result<(), ServerError> {
        if self.is_runner() {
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

impl FromRequest<SharedServer> for SignedRequest {
    type Rejection = ServerError;

    async fn from_request(
        request: Request,
        server: &SharedServer,
    ) -> Result<Self, ServerError> {
        let (parts, body) = request.into_parts();
        let request_signature = read_request_signature(&parts.headers)?;
        let sender = &request_signature.device_id;
        let device = find_trusted_device(server, sender)?;
        verify_request(
            &request_signature,
            &device.signing_public_key,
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

        let device = find_trusted_device(server, sender)?;
        server.admit_request(&request_signature, server.now())?;
        let caller = AuthenticatedDevice {
            device_id: device.id,
            role: device.role,
        };
        Ok(Self {
            caller,
            signed_at: request_signature.timestamp,
            body,
        })
    }
}

fn find_trusted_device(
    server: &Server,
    device_id: &DeviceId,
) -> Result<Device, ServerError> {
    let device = server
        .read(|state| Ok(state.devices.get(device_id).cloned()))?
        .ok_or(ServerError::Unauthenticated("the device is not paired"))?;
    if device.revoked {
        return Err(ServerError::Forbidden("the device has been revoked"));
    }
    let is_founder = device.approved_by.is_none();
    if device.grant.is_none() && !is_founder {
        return Err(ServerError::Forbidden(PAIR_AGAIN_REFUSAL));
    }
    Ok(device)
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
