use std::pin::pin;
use std::sync::Arc;
use std::time::Duration;

use http_body_util::Full;
use hyper::Request;
use hyper::body::Bytes;
use hyper::client::conn::http1;
use hyper_util::rt::TokioIo;
use orchestration_core::peer_address::PeerAddress;
use orchestration_p2p::peer_connection::PeerConnection;
use orchestration_security::request_signing::RequestReceiver;
use tokio::sync::Mutex;
use tokio::time::{Instant, timeout_at};

use super::ServerAnswer;
use super::flowing_answer::{describe_late_answer, read_flowing_answer};
use super::outgoing_request::OutgoingRequest;
use super::peer_dialer::{PeerDialer, describe_lost_peer};
use crate::node_error::NodeError;

const LONGEST_SMALL_BODY: usize = 64 * 1024;

type RequestBody = Full<Bytes>;

#[derive(Debug)]
pub(super) struct PeerLinkRoute {
    receiver: RequestReceiver,
    server: PeerAddress,
    dialer: Arc<PeerDialer>,
    connection: Mutex<Option<PeerConnection>>,
    latest_dial_lost_at: Mutex<Option<Instant>>,
    large_upload_turn: Mutex<()>,
}

impl PeerLinkRoute {
    pub(super) fn new(server: PeerAddress, dialer: Arc<PeerDialer>) -> Self {
        Self {
            receiver: RequestReceiver::PeerServer(server.endpoint_public_key),
            server,
            dialer,
            connection: Mutex::new(None),
            latest_dial_lost_at: Mutex::new(None),
            large_upload_turn: Mutex::new(()),
        }
    }

    pub(super) fn receiver(&self) -> RequestReceiver {
        self.receiver
    }

    pub(super) async fn deliver(
        &self,
        request: OutgoingRequest,
    ) -> Result<ServerAnswer, NodeError> {
        if request.body.len() <= LONGEST_SMALL_BODY {
            return self.deliver_within_limit(request).await;
        }
        let _turn = self.large_upload_turn.lock().await;
        self.deliver_within_limit(request).await
    }

    async fn deliver_within_limit(
        &self,
        request: OutgoingRequest,
    ) -> Result<ServerAnswer, NodeError> {
        let answer = self.exchange(request).await;
        if answer.is_err() {
            *self.connection.lock().await = None;
        }
        answer
    }

    async fn exchange(
        &self,
        request: OutgoingRequest,
    ) -> Result<ServerAnswer, NodeError> {
        let longest_silence = request.timeout;
        let answer_by = Instant::now() + longest_silence;
        let connected = timeout_at(answer_by, self.reuse_or_connect()).await;
        let connection = connected.map_err(|_| describe_late_answer())??;
        let http_request = build_http_request(request)?;
        send_over_connection(
            &connection,
            http_request,
            answer_by,
            longest_silence,
        )
        .await
    }

    async fn reuse_or_connect(&self) -> Result<PeerConnection, NodeError> {
        let asked_at = Instant::now();
        let mut latest_dial_lost_at = self.latest_dial_lost_at.lock().await;
        if let Some(connection) = self.connection.lock().await.as_ref()
            && !connection.is_closed()
        {
            return Ok(connection.clone());
        }
        if latest_dial_lost_at.is_some_and(|lost_at| lost_at >= asked_at) {
            return Err(describe_late_answer());
        }

        let dialed = self.dialer.dial_wherever_it_is(&self.server).await;
        match &dialed {
            Ok(connection) => {
                *self.connection.lock().await = Some(connection.clone());
            }
            Err(_) => *latest_dial_lost_at = Some(Instant::now()),
        }
        dialed
    }
}

fn build_http_request(
    request: OutgoingRequest,
) -> Result<Request<RequestBody>, NodeError> {
    let mut builder =
        Request::builder().method(request.method).uri(&request.path);
    for (name, value) in request.headers {
        builder = builder.header(name, value);
    }
    Ok(builder.body(Full::new(Bytes::from(request.body)))?)
}

async fn send_over_connection(
    connection: &PeerConnection,
    http_request: Request<RequestBody>,
    answer_by: Instant,
    longest_silence: Duration,
) -> Result<ServerAnswer, NodeError> {
    let opened = timeout_at(answer_by, connection.open_stream()).await;
    let stream = opened
        .map_err(|_| describe_late_answer())?
        .map_err(|problem| describe_lost_peer(&problem))?;
    let (mut sender, link) = http1::handshake(TokioIo::new(stream)).await?;

    let mut exchanging = pin!(async move {
        let sending = sender.send_request(http_request);
        let answered = timeout_at(answer_by, sending).await;
        let response = answered.map_err(|_| describe_late_answer())??;
        read_flowing_answer(response, longest_silence).await
    });
    tokio::select! {
        answer = &mut exchanging => answer,
        _link_ended = link => exchanging.await,
    }
}

impl From<hyper::Error> for NodeError {
    fn from(problem: hyper::Error) -> Self {
        Self::ServerUnreachable(problem.to_string())
    }
}
