use std::sync::Arc;
use std::time::Duration;

use hyper::Response;
use reqwest::Body;
use reqwest::redirect::Policy;
use rustls::crypto::CryptoProvider;
use tokio::time::timeout;
use url::Url;

use super::ServerAnswer;
use super::flowing_answer::{describe_late_answer, read_flowing_answer};
use super::outgoing_request::OutgoingRequest;
use super::peer_dialer::PeerDialer;
use crate::node_error::NodeError;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const IDLE_CONNECTION_LIFETIME: Duration = Duration::from_secs(20);

#[derive(Clone, Debug)]
pub(super) struct WebRoute {
    http_client: reqwest::Client,
    base_address: String,
    dialer: Arc<PeerDialer>,
}

impl WebRoute {
    pub(super) fn open(
        base_address: &str,
        dialer: &Arc<PeerDialer>,
    ) -> Result<Self, NodeError> {
        install_crypto_provider();
        let http_client = reqwest::Client::builder()
            .connect_timeout(CONNECT_TIMEOUT)
            .pool_idle_timeout(IDLE_CONNECTION_LIFETIME)
            .redirect(Policy::none())
            .no_proxy()
            .build()?;
        Ok(Self {
            http_client,
            base_address: base_address.to_owned(),
            dialer: Arc::clone(dialer),
        })
    }

    pub(super) async fn deliver(
        &self,
        request: OutgoingRequest,
    ) -> Result<ServerAnswer, NodeError> {
        let address = format!("{}{}", self.base_address, request.path);
        let address = Url::parse(&address)
            .map_err(|_| NodeError::InvalidServerAddress(address))?;
        if !self.dialer.may_reach(&address) {
            return Err(NodeError::OutsideOwnNetwork);
        }

        let longest_silence = request.timeout;
        let mut builder = self
            .http_client
            .request(request.method, address)
            .body(request.body);
        for (name, value) in request.headers {
            builder = builder.header(name, value);
        }

        let answered = timeout(longest_silence, builder.send()).await;
        let response = answered.map_err(|_| describe_late_answer())??;
        let response = Response::<Body>::from(response);
        read_flowing_answer(response, longest_silence).await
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
            rustls::crypto::aws_lc_rs::default_provider().install_default();
    }
}
