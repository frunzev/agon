use std::sync::Arc;
use std::time::Duration;

use orchestration_node::node_error::NodeError;
use orchestration_node::server_address::ServerAddress;
use orchestration_node::server_client::{PeerDialer, ServerClient};
use orchestration_p2p::peer_configuration::{PeerConfiguration, RelayChoice};
use orchestration_p2p::service_endpoint::{
    APP_SERVER_PROTOCOL_NAME, ServiceEndpoint,
};
use orchestration_security::peer_addresses::generate_peer_secret;
use proptest::prelude::*;
use tokio::task::JoinSet;
use tokio::time::sleep;

use crate::support::runner_access::test_runtime;
use crate::support::test_device::{describe, fail};

const CROWD_CASES: u32 = 1;
const STREAMS_PER_LINK: usize = 100;
const LOCAL_RELAY_ADDRESS: &str = "http://127.0.0.1:9";
const CROWDING_PAUSE: Duration = Duration::from_secs(2);

type HealthAnswers = Vec<Result<(), NodeError>>;

async fn bind_server() -> Result<ServiceEndpoint, String> {
    let secret_key = generate_peer_secret().map_err(describe)?;
    let configuration = PeerConfiguration {
        secret_key: *secret_key,
        relay: RelayChoice::Disabled,
    };
    let protocols = vec![APP_SERVER_PROTOCOL_NAME.to_vec()];
    ServiceEndpoint::bind(configuration, protocols)
        .await
        .map_err(describe)
}

async fn crowd_a_link_that_ends(
    request_count: usize,
) -> Result<HealthAnswers, String> {
    let endpoint = bind_server().await?;
    let address = ServerAddress::Peer(endpoint.peer_address());
    let relay = RelayChoice::Custom(LOCAL_RELAY_ADDRESS.to_owned());
    let dialer = Arc::new(PeerDialer::new(relay));
    let client = ServerClient::connect(&address, &dialer).map_err(describe)?;

    let mut asking = JoinSet::new();
    for _ in 0..request_count {
        let asking_client = client.clone();
        asking.spawn(async move { asking_client.check_health().await });
    }
    let link = endpoint.accept().await.map_err(describe)?;
    sleep(CROWDING_PAUSE).await;
    link.close();

    let answers = asking.join_all().await;
    dialer.close().await;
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
