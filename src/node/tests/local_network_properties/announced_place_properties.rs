use std::net::UdpSocket;
use std::sync::Arc;
use std::time::Duration;

use orchestration_core::peer_address::PeerAddress;
use orchestration_node::node_error::NodeError;
use orchestration_node::server_address::ServerAddress;
use orchestration_node::server_client::{PeerDialer, ServerClient};
use orchestration_security::peer_addresses::generate_peer_secret;
use proptest::prelude::*;
use tokio::time::sleep;

use crate::local_network_properties::announcing::{
    Announcer, take_silent_port,
};
use crate::local_network_properties::counting_peer_server::CountingPeerServer;
use crate::local_network_properties::crowded_link_properties::{
    HealthAnswers, open_server,
};
use crate::local_network_properties::search_joining::search_cases;
use crate::support::link_points::open_point;
use crate::support::peer_samples::any_secret;
use crate::support::runner_access::test_runtime;
use crate::support::server_access::use_peer_server;
use crate::support::test_device::{describe, fail};

fn announce_another_place(
    server: &PeerAddress,
) -> Result<(UdpSocket, Announcer), String> {
    let silent_socket = take_silent_port()?;
    let other_place = silent_socket.local_addr().map_err(describe)?;
    let other_address = ServerAddress::Peer(PeerAddress {
        direct_addresses: vec![other_place],
        ..server.clone()
    });
    let mut announcer = Announcer::start()?;
    announcer.announce_server_address(
        &other_address.to_string(),
        other_place.port(),
    )?;
    Ok((silent_socket, announcer))
}

fn silence_after_the_search_began() -> impl Strategy<Value = Duration> {
    (1_500_u64..3_500).prop_map(Duration::from_millis)
}

async fn ask_a_server_that_hangs_up(
    request_count: usize,
) -> Result<(HealthAnswers, usize), String> {
    let caller_secret = generate_peer_secret().map_err(describe)?;
    let caller = Arc::new(open_point(&caller_secret).map_err(describe)?);
    let (endpoint, server_address) = open_server(&caller.address())?;
    let _announced = announce_another_place(&server_address)?;
    let dialer = Arc::new(PeerDialer::default());
    dialer.call_from(&caller);
    let address = ServerAddress::Peer(server_address);
    let client = ServerClient::connect(&address, &dialer).map_err(describe)?;

    let mut arrived_count = 0;
    let hanging_up = async {
        while let Ok(link) = endpoint.accept().await {
            if link.accept_stream().await.is_ok() {
                arrived_count += 1;
            }
            link.cut_off();
        }
    };
    let asking = async {
        let mut answers = HealthAnswers::new();
        for _ in 0..request_count {
            answers.push(client.check_health().await);
        }
        answers
    };
    let answers = tokio::select! {
        () = hanging_up => HealthAnswers::new(),
        answers = asking => answers,
    };
    Ok((answers, arrived_count))
}

proptest! {
    #![proptest_config(search_cases())]

    #[test]
    fn test_dial_wherever_it_is_property_another_place_hides_no_late_server(
        caller_secret in any_secret(),
        silence in silence_after_the_search_began(),
    ) {
        let server = CountingPeerServer::start().map_err(fail)?;
        let known_address = server.peer_address();
        let _announced =
            announce_another_place(&known_address).map_err(fail)?;

        let answer =
            use_peer_server(&caller_secret, &known_address, async |client| {
                let opening = async {
                    sleep(silence).await;
                    server.know_caller(&caller_secret)
                };
                let (opened, answer) =
                    tokio::join!(opening, client.check_health());
                opened.map_err(NodeError::ServerUnreachable)?;
                Ok(answer)
            })
            .map_err(fail)?;

        let is_reached =
            matches!(answer, Err(NodeError::ServerRejected { .. }));
        prop_assert!(is_reached, "{:?}", answer);
    }

    #[test]
    fn test_deliver_property_a_request_with_a_lost_answer_is_not_repeated(
        request_count in 1_usize..4,
    ) {
        let runtime = test_runtime().map_err(fail)?;

        let (answers, arrived_count) = runtime
            .block_on(ask_a_server_that_hangs_up(request_count))
            .map_err(fail)?;

        for answer in &answers {
            let is_unreachable =
                matches!(answer, Err(NodeError::ServerUnreachable(_)));
            prop_assert!(is_unreachable, "{:?}", answer);
        }
        prop_assert_eq!(answers.len(), request_count);
        prop_assert_eq!(arrived_count, request_count);
    }
}
