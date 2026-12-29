use std::convert::Infallible;
use std::net::Ipv4Addr;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, ready};
use std::time::Duration;
use std::vec::IntoIter;

use axum::Router;
use axum::body::{Body, HttpBody};
use hyper::body::{Bytes, Frame, SizeHint};
use orchestration_node::node_error::NodeError;
use orchestration_node::server_address::ServerAddress;
use orchestration_node::server_client::{PeerDialer, ServerClient};
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_security::identity::DeviceIdentity;
use proptest::prelude::*;
use tokio::net::TcpListener;
use tokio::time::{Sleep, sleep, timeout};

use crate::link_properties::link_runtime::build_runtime;
use crate::link_properties::own_servers::call_own_servers;
use crate::support::peer_samples::any_secret;
use crate::support::property_failure::fail;

const COPY_CASES: u32 = 2;
const NO_REVISION: u64 = 0;
const LARGEST_ANSWER_BYTES: u64 = 512 * 1024 * 1024;
const PIECE: &[u8] = b"a piece of the copy";
const FLOWING_SILENCE: Duration = Duration::from_secs(3);
const SHORTEST_PAUSE_MILLISECONDS: u64 = 500;
const LONGEST_PAUSE_MILLISECONDS: u64 = 600;
const FEWEST_SLOW_PIECES: usize = 7;
const MOST_SLOW_PIECES: usize = 8;
const SHORT_SILENCE: Duration = Duration::from_millis(500);
const ENDLESS_PAUSE: Duration = Duration::from_secs(3600);
const MOST_QUICK_PIECES: usize = 4;
const PATIENCE: Duration = Duration::from_secs(20);

type FetchedCopy = Result<Option<Vec<u8>>, NodeError>;

#[derive(Debug)]
struct FlowingCopy {
    pauses: IntoIter<Duration>,
    current_pause: Pin<Box<Sleep>>,
    announced_length: Option<u64>,
}

impl FlowingCopy {
    fn begin(pauses: Vec<Duration>) -> Self {
        Self {
            pauses: pauses.into_iter(),
            current_pause: Box::pin(sleep(Duration::ZERO)),
            announced_length: None,
        }
    }
}

impl HttpBody for FlowingCopy {
    type Data = Bytes;
    type Error = Infallible;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, Infallible>>> {
        ready!(self.current_pause.as_mut().poll(context));
        let Some(pause) = self.pauses.next() else {
            return Poll::Ready(None);
        };
        self.current_pause = Box::pin(sleep(pause));
        Poll::Ready(Some(Ok(Frame::data(Bytes::from_static(PIECE)))))
    }

    fn size_hint(&self) -> SizeHint {
        self.announced_length
            .map_or_else(SizeHint::default, SizeHint::with_exact)
    }
}

fn answer_with_pauses(pauses: &[Duration]) -> Router {
    let pauses = pauses.to_vec();
    Router::new().fallback(move || {
        let copy = FlowingCopy::begin(pauses.clone());
        async move { Body::new(copy) }
    })
}

fn announce_length(announced_length: u64) -> Router {
    Router::new().fallback(move || async move {
        Body::new(FlowingCopy {
            announced_length: Some(announced_length),
            ..FlowingCopy::begin(vec![ENDLESS_PAUSE])
        })
    })
}

async fn call_web_server(router: Router) -> Result<ServerClient, NodeError> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
    let address = format!("http://{}", listener.local_addr()?);
    tokio::spawn(async move { axum::serve(listener, router).await });
    let dialer = Arc::new(PeerDialer::default());
    ServerClient::connect(&ServerAddress::parse(&address)?, &dialer)
}

async fn fetch_over_each_route(
    client_secret: &EndpointSecret,
    server_secret: EndpointSecret,
    answers: Router,
    longest_silence: Duration,
) -> Result<[FetchedCopy; 2], NodeError> {
    let identity = Arc::new(DeviceIdentity::generate()?);
    let servers = vec![(server_secret, answers.clone())];
    let peer_client = call_own_servers(client_secret, servers)?;
    let web_client = call_web_server(answers).await?;
    let peer_requests = peer_client.signed(&identity);
    let web_requests = web_client.signed(&identity);

    let (over_peer_link, over_web) = tokio::join!(
        peer_requests.fetch_replica(NO_REVISION, longest_silence),
        web_requests.fetch_replica(NO_REVISION, longest_silence),
    );
    Ok([over_peer_link, over_web])
}

fn slow_pauses() -> impl Strategy<Value = Vec<Duration>> {
    let pause = (SHORTEST_PAUSE_MILLISECONDS..=LONGEST_PAUSE_MILLISECONDS)
        .prop_map(Duration::from_millis);
    prop::collection::vec(pause, FEWEST_SLOW_PIECES..=MOST_SLOW_PIECES)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(COPY_CASES))]

    #[test]
    fn test_fetch_replica_property_a_flowing_copy_arrives_however_long(
        [client_secret, server_secret] in [any_secret(), any_secret()],
        pauses in slow_pauses(),
    ) {
        prop_assume!(client_secret != server_secret);
        let fetching = fetch_over_each_route(
            &client_secret,
            server_secret,
            answer_with_pauses(&pauses),
            FLOWING_SILENCE,
        );

        let copies = build_runtime()?.block_on(fetching).map_err(fail)?;

        for copy in copies {
            let whole_copy = PIECE.repeat(pauses.len());
            prop_assert_eq!(copy.map_err(fail)?, Some(whole_copy));
        }
    }

    #[test]
    fn test_fetch_replica_property_only_silence_ends_a_copy(
        [client_secret, server_secret] in [any_secret(), any_secret()],
        quick_piece_count in 0..MOST_QUICK_PIECES,
    ) {
        prop_assume!(client_secret != server_secret);
        let mut pauses = vec![Duration::ZERO; quick_piece_count];
        pauses.push(ENDLESS_PAUSE);
        let fetching = fetch_over_each_route(
            &client_secret,
            server_secret,
            answer_with_pauses(&pauses),
            SHORT_SILENCE,
        );

        let given_up = build_runtime()?
            .block_on(async { timeout(PATIENCE, fetching).await })
            .map_err(fail)?
            .map_err(fail)?;

        for copy in given_up {
            let is_unreachable =
                matches!(copy, Err(NodeError::ServerUnreachable(_)));
            prop_assert!(is_unreachable, "{:?}", copy);
        }
    }

    #[test]
    fn test_fetch_replica_property_a_too_large_copy_is_refused_at_once(
        [client_secret, server_secret] in [any_secret(), any_secret()],
        announced_length in LARGEST_ANSWER_BYTES + 1..=u64::MAX / 2,
    ) {
        prop_assume!(client_secret != server_secret);
        let fetching = fetch_over_each_route(
            &client_secret,
            server_secret,
            announce_length(announced_length),
            ENDLESS_PAUSE,
        );

        let refused = build_runtime()?
            .block_on(async { timeout(PATIENCE, fetching).await })
            .map_err(fail)?
            .map_err(fail)?;

        for copy in refused {
            let is_refused =
                matches!(copy, Err(NodeError::UnexpectedAnswer(_)));
            prop_assert!(is_refused, "{:?}", copy);
        }
    }
}
