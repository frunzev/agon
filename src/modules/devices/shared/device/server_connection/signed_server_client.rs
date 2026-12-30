use std::sync::Arc;

use agon_shared::encryption::DeviceIdentity;
use reqwest::Method;
use serde::Serialize;
use serde::de::DeserializeOwned;

use super::outgoing_request::OutgoingRequest;
use super::server_client::{ServerClient, decode_answer};
use crate::devices::shared::NodeError;

#[derive(Clone, Copy, Debug)]
pub struct SignedServerClient<'client> {
    server: &'client ServerClient,
    identity: &'client Arc<DeviceIdentity>,
    key_revision: Option<u64>,
}

impl<'client> SignedServerClient<'client> {
    pub(super) fn new(
        server: &'client ServerClient,
        identity: &'client Arc<DeviceIdentity>,
    ) -> Self {
        Self {
            server,
            identity,
            key_revision: None,
        }
    }

    pub(crate) fn holding_keys(self, key_revision: u64) -> Self {
        Self {
            key_revision: Some(key_revision),
            ..self
        }
    }

    pub(crate) async fn fetch<Answer: DeserializeOwned>(
        &self,
        path: &str,
    ) -> Result<Answer, NodeError> {
        let request = OutgoingRequest::without_body(Method::GET, path);
        let answer = self.send_request(request).await?;
        decode_answer(&answer)
    }

    pub(crate) async fn exchange<Body: Serialize, Answer: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        body: &Body,
    ) -> Result<Answer, NodeError> {
        let request = OutgoingRequest::with_json_body(method, path, body)?;
        let answer = self.send_request(request).await?;
        decode_answer(&answer)
    }

    pub(crate) async fn submit<Body: Serialize>(
        &self,
        method: Method,
        path: &str,
        body: &Body,
    ) -> Result<(), NodeError> {
        let request = OutgoingRequest::with_json_body(method, path, body)?;
        self.send_request(request).await?;
        Ok(())
    }

    pub(crate) async fn post_repeatable_when<Body: Serialize>(
        &self,
        is_repeatable: bool,
        path: &str,
        body: &Body,
    ) -> Result<Vec<u8>, NodeError> {
        let request =
            OutgoingRequest::with_json_body(Method::POST, path, body)?;
        self.send_request(request.repeatable_when(is_repeatable))
            .await
    }

    pub(crate) async fn submit_without_body(
        &self,
        method: Method,
        path: &str,
    ) -> Result<Vec<u8>, NodeError> {
        let request = OutgoingRequest::without_body(method, path);
        self.send_request(request).await
    }

    pub(crate) async fn send_json(
        &self,
        method: Method,
        path: &str,
        json_body: Vec<u8>,
    ) -> Result<Vec<u8>, NodeError> {
        let mut request = OutgoingRequest::without_body(method, path);
        request.body = json_body;
        self.send_request(request).await
    }

    pub(crate) async fn send_request(
        &self,
        request: OutgoingRequest,
    ) -> Result<Vec<u8>, NodeError> {
        let request = match self.key_revision {
            Some(key_revision) => request.stating_keys(key_revision),
            None => request,
        };
        self.server.send_signed(self.identity, request).await
    }
}
