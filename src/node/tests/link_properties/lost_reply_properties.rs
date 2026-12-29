use std::net::Ipv4Addr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::Router;
use axum::http::StatusCode;
use orchestration_node::link_point::LinkPoint;
use orchestration_node::node_error::NodeError;
use orchestration_node::server_address::ServerAddress;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::service_endpoint::ServiceEndpoint;
use orchestration_security::identity::DeviceIdentity;
use proptest::prelude::*;
use tokio::io::AsyncRead;
use tokio::net::TcpListener;

use crate::link_properties::link_runtime::build_runtime;
use crate::link_properties::lost_actions::{Action, any_action};
use crate::link_properties::own_servers::{
    answer_calls, call_in_order, open_own_server,
};
use crate::link_properties::request_reading::read_whole_request;
use crate::support::link_points::open_point;
use crate::support::peer_samples::any_secret;
use crate::support::property_failure::fail;

const LOST_REPLY_CASES: u32 = 32;

type RequestCount = Arc<AtomicUsize>;

#[derive(Clone, Copy, Debug)]
enum FirstServer {
    LosesReplies,
    Refuses,
    IsStandby,
}

struct Town {
    link_point: Arc<LinkPoint>,
    addresses: Vec<ServerAddress>,
}

fn build_counting_router(count: &RequestCount, status: StatusCode) -> Router {
    let count = Arc::clone(count);
    Router::new().fallback(async move || {
        count.fetch_add(1, Ordering::SeqCst);
        status
    })
}

async fn take_request_and_leave(
    mut stream: impl AsyncRead + Unpin,
    count: RequestCount,
) {
    if read_whole_request(&mut stream).await.is_ok() {
        count.fetch_add(1, Ordering::SeqCst);
    }
}

async fn lose_peer_replies(endpoint: ServiceEndpoint, count: RequestCount) {
    while let Ok(connection) = endpoint.accept().await {
        while let Ok(stream) = connection.accept_stream().await {
            take_request_and_leave(stream, Arc::clone(&count)).await;
        }
    }
}

async fn lose_web_replies(listener: TcpListener, count: RequestCount) {
    while let Ok((stream, _caller)) = listener.accept().await {
        take_request_and_leave(stream, Arc::clone(&count)).await;
    }
}

impl Town {
    fn open(client_secret: &EndpointSecret) -> Result<Self, NodeError> {
        Ok(Self {
            link_point: Arc::new(open_point(client_secret)?),
            addresses: Vec::new(),
        })
    }

    async fn listen(&mut self) -> Result<TcpListener, NodeError> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
        let address = format!("http://{}", listener.local_addr()?);
        self.addresses.push(ServerAddress::parse(&address)?);
        Ok(listener)
    }

    async fn add_answering(
        &mut self,
        peer_secret: Option<&EndpointSecret>,
        router: Router,
    ) -> Result<(), NodeError> {
        if let Some(secret) = peer_secret {
            let (endpoint, address) =
                open_own_server(&self.link_point, secret)?;
            self.addresses.push(address);
            tokio::spawn(answer_calls(endpoint, router));
        } else {
            let listener = self.listen().await?;
            tokio::spawn(async move { axum::serve(listener, router).await });
        }
        Ok(())
    }

    async fn add_losing(
        &mut self,
        peer_secret: Option<&EndpointSecret>,
        count: RequestCount,
    ) -> Result<(), NodeError> {
        if let Some(secret) = peer_secret {
            let (endpoint, address) =
                open_own_server(&self.link_point, secret)?;
            self.addresses.push(address);
            tokio::spawn(lose_peer_replies(endpoint, count));
        } else {
            let listener = self.listen().await?;
            tokio::spawn(lose_web_replies(listener, count));
        }
        Ok(())
    }
}

async fn count_deliveries(
    client_secret: &EndpointSecret,
    peer_secrets: [Option<&EndpointSecret>; 2],
    first_server: FirstServer,
    action: &Action,
) -> Result<([usize; 2], Result<(), NodeError>), NodeError> {
    let counts = [RequestCount::default(), RequestCount::default()];
    let mut town = Town::open(client_secret)?;
    match first_server {
        FirstServer::LosesReplies => {
            let count = Arc::clone(&counts[0]);
            town.add_losing(peer_secrets[0], count).await?;
        }
        FirstServer::Refuses => drop(town.listen().await?),
        FirstServer::IsStandby => {
            let router = build_counting_router(
                &counts[0],
                StatusCode::MISDIRECTED_REQUEST,
            );
            town.add_answering(peer_secrets[0], router).await?;
        }
    }
    let router = build_counting_router(&counts[1], StatusCode::OK);
    town.add_answering(peer_secrets[1], router).await?;

    let identity = Arc::new(DeviceIdentity::generate()?);
    let client = call_in_order(&town.link_point, &town.addresses)?;
    let outcome = action.carry_out(&client, &identity).await;
    Ok((counts.map(|count| count.load(Ordering::SeqCst)), outcome))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(LOST_REPLY_CASES))]

    #[test]
    fn test_deliver_property_a_lost_reply_never_doubles_an_action(
        [client_secret, first_secret, second_secret] in
            [any_secret(), any_secret(), any_secret()],
        are_peers in any::<[bool; 2]>(),
        action in any_action(),
    ) {
        prop_assume!(first_secret != second_secret);
        prop_assume!(client_secret != first_secret);
        prop_assume!(client_secret != second_secret);
        let peer_secrets = [
            are_peers[0].then_some(&first_secret),
            are_peers[1].then_some(&second_secret),
        ];

        let counting = count_deliveries(
            &client_secret,
            peer_secrets,
            FirstServer::LosesReplies,
            &action,
        );
        let (counts, outcome) =
            build_runtime()?.block_on(counting).map_err(fail)?;

        let may_be_repeated = action.may_be_repeated();
        prop_assert_eq!(counts, [1, usize::from(may_be_repeated)]);
        if !may_be_repeated {
            let is_told =
                matches!(outcome, Err(NodeError::ServerUnreachable(_)));
            prop_assert!(is_told, "{:?}", outcome);
        }
    }

    #[test]
    fn test_deliver_property_an_action_nobody_took_reaches_the_next_server(
        [client_secret, first_secret, second_secret] in
            [any_secret(), any_secret(), any_secret()],
        are_peers in any::<[bool; 2]>(),
        is_standby in any::<bool>(),
        action in any_action(),
    ) {
        prop_assume!(first_secret != second_secret);
        prop_assume!(client_secret != first_secret);
        prop_assume!(client_secret != second_secret);
        let peer_secrets = [
            are_peers[0].then_some(&first_secret),
            are_peers[1].then_some(&second_secret),
        ];
        let first_server = if is_standby {
            FirstServer::IsStandby
        } else {
            FirstServer::Refuses
        };

        let counting = count_deliveries(
            &client_secret,
            peer_secrets,
            first_server,
            &action,
        );
        let (counts, _outcome) =
            build_runtime()?.block_on(counting).map_err(fail)?;

        prop_assert_eq!(counts, [usize::from(is_standby), 1]);
    }
}
