use std::time::Duration;

use rustls::crypto::CryptoProvider;

use super::ServerAnswer;
use super::outgoing_request::OutgoingRequest;
use crate::node_error::NodeError;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Clone, Debug)]
pub(super) struct WebRoute {
    http_client: reqwest::Client,
    base_address: String,
}

impl WebRoute {
    pub(super) fn open(base_address: &str) -> Result<Self, NodeError> {
        install_crypto_provider();
        let http_client = reqwest::Client::builder()
            .connect_timeout(CONNECT_TIMEOUT)
            .build()?;
        Ok(Self {
            http_client,
            base_address: base_address.to_owned(),
        })
    }

    pub(super) async fn deliver(
        &self,
        request: OutgoingRequest,
    ) -> Result<ServerAnswer, NodeError> {
        let address = format!("{}{}", self.base_address, request.path);
        let mut builder = self
            .http_client
            .request(request.method, address)
            .timeout(request.timeout)
            .body(request.body);
        for (name, value) in request.headers {
            builder = builder.header(name, value);
        }

        let response = builder.send().await?;
        let status = response.status();
        let body = response.bytes().await?;
        Ok(ServerAnswer {
            status,
            body: body.to_vec(),
        })
    }
}

impl From<reqwest::Error> for NodeError {
    fn from(problem: reqwest::Error) -> Self {
        Self::ServerUnreachable(problem.to_string())
    }
}

fn install_crypto_provider() {
    if CryptoProvider::get_default().is_none() {
        let _installed_meanwhile =
            rustls::crypto::ring::default_provider().install_default();
    }
}
