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
use tokio::task::JoinSet;
use tokio::time::{Instant, timeout_at};

use super::ServerAnswer;
use super::flowing_answer::{describe_late_answer, read_flowing_answer};
use super::outgoing_request::OutgoingRequest;
use super::peer_dialer::{PeerDialer, describe_lost_peer};
use crate::node_error::NodeError;

const LONGEST_SMALL_BODY: usize = 64 * 1024;
const LONGEST_WAIT_AFTER_A_LOST_DIAL: Duration = Duration::from_secs(6);

type RequestBody = Full<Bytes>;

#[derive(Clone, Copy, Debug)]
struct LostDial {
    started_at: Instant,
    lost_at: Instant,
}

#[derive(Debug)]
pub(super) struct PeerLinkRoute {
    receiver: RequestReceiver,
    server: PeerAddress,
    dialer: Arc<PeerDialer>,
    connection: Mutex<Option<PeerConnection>>,
    latest_lost_dial: Mutex<Option<LostDial>>,
    large_upload_turn: Mutex<()>,
}

impl PeerLinkRoute {
    pub(super) fn new(server: PeerAddress, dialer: Arc<PeerDialer>) -> Self {
        Self {
            receiver: RequestReceiver::PeerServer(server.endpoint_public_key),
            server,
            dialer,
            connection: Mutex::new(None),
            latest_lost_dial: Mutex::new(None),
            large_upload_turn: Mutex::new(()),
        }
    }

    pub(super) fn receiver(&self) -> RequestReceiver {
        self.receiver
    }

    /// Delivers in a task of its own: a caller may pause a request that it
    /// waits for, and that must not hold up the others on this link.
    pub(super) async fn deliver(
        self: &Arc<Self>,
        request: OutgoingRequest,
    ) -> Result<ServerAnswer, NodeError> {
        let route = Arc::clone(self);
        let mut delivery = JoinSet::new();
        delivery.spawn(async move { route.deliver_in_turn(request).await });
        let delivered = delivery.join_next().await;
        delivered.unwrap_or_else(|| Ok(Err(describe_late_answer())))?
    }

    async fn deliver_in_turn(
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
        let connection = connected.or(Err(describe_late_answer()))??;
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
        let mut latest_lost_dial = self.latest_lost_dial.lock().await;
        if let Some(connection) = self.connection.lock().await.as_ref()
            && !connection.is_closed()
        {
            return Ok(connection.clone());
        }
        let lost_dial =
            latest_lost_dial.filter(|dial| dial.lost_at >= asked_at);
        if lost_dial.is_some_and(|dial| dial.started_at >= asked_at) {
            return Err(describe_late_answer());
        }

        let started_at = Instant::now();
        let dialing = self.dialer.dial_wherever_it_is(&self.server);
        // The server may have come back since that older dial began.
        let dialed = if lost_dial.is_some() {
            let dial_until = asked_at + LONGEST_WAIT_AFTER_A_LOST_DIAL;
            let dialed = timeout_at(dial_until, dialing).await;
            dialed.unwrap_or_else(|_| Err(describe_late_answer()))
        } else {
            dialing.await
        };
        match &dialed {
            Ok(connection) => {
                *self.connection.lock().await = Some(connection.clone());
            }
            Err(_) => {
                let lost_at = Instant::now();
                *latest_lost_dial = Some(LostDial {
                    started_at,
                    lost_at,
                });
            }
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
        .or(Err(describe_late_answer()))?
        .map_err(|problem| describe_lost_peer(&problem))?;
    let (mut sender, link) = http1::handshake(TokioIo::new(stream)).await?;

    let mut exchanging = pin!(async move {
        let sending = sender.send_request(http_request);
        let answered = timeout_at(answer_by, sending).await;
        let response = answered.or(Err(describe_late_answer()))??;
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
