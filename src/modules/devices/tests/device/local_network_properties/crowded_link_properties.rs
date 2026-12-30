use std::slice;
use std::sync::Arc;
use std::time::Duration;

use agon_modules::devices::{
    APP_SERVER_PROTOCOL_NAME, EndpointKeys, EndpointSecret, NodeError,
    PeerAddress, PeerDialer, ServerAddress, ServerClient, ServiceEndpoint,
    generate_peer_secret,
};
use proptest::prelude::*;
use tokio::task::JoinSet;
use tokio::time::sleep;

use crate::support::error_description::describe;
use crate::support::link_points::{open_own_door, open_point};
use crate::support::property_failure::fail;
use crate::support::runner_access::test_runtime;

const CROWD_CASES: u32 = 1;
const STREAMS_PER_LINK: usize = 100;
const CROWDING_PAUSE: Duration = Duration::from_secs(2);

pub(crate) type HealthAnswers = Vec<Result<(), NodeError>>;

pub(crate) fn open_server(
    caller: &PeerAddress,
) -> Result<(ServiceEndpoint, PeerAddress), String> {
    let secret: EndpointSecret = generate_peer_secret().map_err(describe)?;
    let front_door = open_own_door().map_err(describe)?;
    let protocols = vec![APP_SERVER_PROTOCOL_NAME.to_vec()];
    let endpoint = ServiceEndpoint::open(&front_door, &secret, protocols)
        .map_err(describe)?;
    endpoint
        .know_only(slice::from_ref(caller))
        .map_err(describe)?;
    let keys = EndpointKeys::from_secret(&secret);
    let server_address = keys.address_at(front_door.own_places());
    Ok((endpoint, server_address))
}

async fn crowd_a_link_that_ends(
    request_count: usize,
) -> Result<HealthAnswers, String> {
    let caller_secret = generate_peer_secret().map_err(describe)?;
    let caller = Arc::new(open_point(&caller_secret).map_err(describe)?);
    let (endpoint, server_address) = open_server(&caller.address())?;
    let address = ServerAddress::Peer(server_address);
    let dialer = Arc::new(PeerDialer::default());
    dialer.call_from(&caller);
    let client = ServerClient::connect(&address, &dialer).map_err(describe)?;

    let mut asking = JoinSet::new();
    for _ in 0..request_count {
        let asking_client = client.clone();
        asking.spawn(async move { asking_client.check_health().await });
    }
    let link = endpoint.accept().await.map_err(describe)?;
    sleep(CROWDING_PAUSE).await;
    link.cut_off();

    let answers = asking.join_all().await;
    caller.close().await;
    endpoint.close().await;
    Ok(answers)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CROWD_CASES))]

    #[test]
    fn test_send_over_connection_property_waiting_requests_hear_the_end(
        waiting_count in 1_usize..8,
    ) {
        let request_count = STREAMS_PER_LINK + waiting_count;
        let runtime = test_runtime().map_err(fail)?;

        let answers = runtime
            .block_on(crowd_a_link_that_ends(request_count))
            .map_err(fail)?;

        prop_assert_eq!(answers.len(), request_count);
        for answer in answers {
            let is_unreachable =
                matches!(answer, Err(NodeError::ServerUnreachable(_)));
            prop_assert!(is_unreachable, "{:?}", answer);
        }
    }
}
