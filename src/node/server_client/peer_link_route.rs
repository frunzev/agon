use std::pin::pin;
use std::sync::Arc;
use std::time::Duration;

use http_body_util::Full;
use hyper::Request;
use hyper::body::Bytes;
use hyper::client::conn::http1;
use hyper_util::rt::TokioIo;
use orchestration_core::peer_address::PeerAddress;
use orchestration_p2p::peer_connection::{PeerConnection, PeerStream};
use orchestration_security::request_signing::RequestReceiver;
use tokio::sync::Mutex;
use tokio::task::JoinSet;
use tokio::time::{Instant, timeout_at};

use super::ServerAnswer;
use super::flowing_answer::{describe_late_answer, read_flowing_answer};
use super::lost_request::LostRequest;
use super::outgoing_request::OutgoingRequest;
use super::peer_dialer::{PeerDialer, describe_lost_peer};
use crate::node_error::NodeError;

const LONGEST_SMALL_BODY: usize = 64 * 1024;
const LONGEST_WAIT_AFTER_A_LOST_DIAL: Duration = Duration::from_secs(6);

type RequestBody = Full<Bytes>;
type HttpStream = (
    http1::SendRequest<RequestBody>,
    http1::Connection<TokioIo<PeerStream>, RequestBody>,
);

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

    pub(super) async fn deliver(
        self: &Arc<Self>,
        request: OutgoingRequest,
    ) -> Result<ServerAnswer, LostRequest> {
        let route = Arc::clone(self);
        let mut delivery = JoinSet::new();
        delivery.spawn(async move { route.deliver_in_turn(request).await });
        match delivery.join_next().await {
            Some(Ok(delivered)) => delivered,
            Some(Err(problem)) => Err(LostRequest::MaybeDone(problem.into())),
            None => Err(LostRequest::NeverSent(describe_late_answer())),
        }
    }

    async fn deliver_in_turn(
        &self,
        request: OutgoingRequest,
    ) -> Result<ServerAnswer, LostRequest> {
        if request.body.len() <= LONGEST_SMALL_BODY {
            return self.exchange(request).await;
        }
        let _turn = self.large_upload_turn.lock().await;
        self.exchange(request).await
    }

    async fn exchange(
        &self,
        request: OutgoingRequest,
    ) -> Result<ServerAnswer, LostRequest> {
        let longest_silence = request.timeout;
        let answer_by = Instant::now() + longest_silence;
        let connected = timeout_at(answer_by, self.reuse_or_connect()).await;
        let connection = connected
            .unwrap_or_else(|_| Err(describe_late_answer()))
            .map_err(LostRequest::NeverSent)?;

        let answer = send_over_connection(
            &connection,
            request.sign_for(&self.receiver),
            answer_by,
            longest_silence,
        )
        .await;
        if answer.is_err() {
            self.let_go_of(&connection).await;
        }
        answer
    }

    async fn let_go_of(&self, failed: &PeerConnection) {
        let mut held_connection = self.connection.lock().await;
        held_connection.take_if(|held| held.is_same_as(failed));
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
    signed_request: Result<OutgoingRequest, NodeError>,
    answer_by: Instant,
    longest_silence: Duration,
) -> Result<ServerAnswer, LostRequest> {
    let http_request = signed_request
        .and_then(build_http_request)
        .map_err(LostRequest::NeverSent)?;
    let (mut sender, link) = timeout_at(answer_by, open_stream(connection))
        .await
        .unwrap_or_else(|_| Err(describe_late_answer()))
        .map_err(LostRequest::NeverSent)?;

    let mut exchanging = pin!(async move {
        let sending = sender.send_request(http_request);
        let answered = timeout_at(answer_by, sending).await;
        let response = answered.or(Err(describe_late_answer()))??;
        read_flowing_answer(response, longest_silence).await
    });
    let answer = tokio::select! {
        answer = &mut exchanging => answer,
        _link_ended = link => exchanging.await,
    };
    answer.map_err(LostRequest::MaybeDone)
}

async fn open_stream(
    connection: &PeerConnection,
) -> Result<HttpStream, NodeError> {
    let stream = connection
        .open_stream()
        .await
        .map_err(|problem| describe_lost_peer(&problem))?;
    Ok(http1::handshake(TokioIo::new(stream)).await?)
}

impl From<hyper::Error> for NodeError {
    fn from(problem: hyper::Error) -> Self {
        Self::ServerUnreachable(problem.to_string())
    }
}
