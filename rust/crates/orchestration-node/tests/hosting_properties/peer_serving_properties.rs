use orchestration_core::peer_address::PeerAddress;
use orchestration_node::node_error::NodeError;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use proptest::prelude::*;
use tokio::task::JoinSet;

use crate::hosting_properties::hosting_desk::{
    heavy_cases, read_group_over_peer_link, read_hosted_peer_address,
    read_own_group, shared_hosting,
};
use crate::hosting_properties::shared_peer_link::use_shared_peer_link;
use crate::support::link_points::open_point;
use crate::support::runner_access::test_runtime;
use crate::support::server_access::check_health_as;
use crate::support::test_device::{describe, fail};

const WRONG_PROTOCOL: &[u8] = b"agents-orchestration/not-the-app-server/0";

fn is_wrong_protocol_answered(
    caller_secret: &EndpointSecret,
    server: &PeerAddress,
) -> Result<bool, String> {
    test_runtime()?.block_on(async {
        let caller = open_point(caller_secret).map_err(describe)?;
        caller.know_servers(vec![server.clone()]);
        let calling = caller.endpoint();
        let connected =
            calling.connect_to_service(server, WRONG_PROTOCOL).await;
        caller.close().await;
        Ok(connected.is_ok())
    })
}

proptest! {
    #![proptest_config(heavy_cases(2))]

    #[test]
    fn test_serve_over_peer_link_property_answers_fresh_links(
        link_count in 1_usize..4,
    ) {
        let hosting = shared_hosting().map_err(fail)?;
        let peer_address =
            read_hosted_peer_address(&hosting.device).map_err(fail)?;

        for _ in 0..link_count {
            let answered = check_health_as(&hosting.device, &peer_address);
            prop_assert_eq!(answered, Ok(()));
        }
    }

    #[test]
    fn test_serve_over_peer_link_property_a_refused_handshake_keeps_serving(
        refusal_count in 1_usize..3,
    ) {
        let hosting = shared_hosting().map_err(fail)?;
        let peer_address =
            read_hosted_peer_address(&hosting.device).map_err(fail)?;
        let caller_secret =
            hosting.device.load_peer_secret().map_err(fail)?;

        for _ in 0..refusal_count {
            let is_answered =
                is_wrong_protocol_answered(&caller_secret, &peer_address)
                    .map_err(fail)?;
            prop_assert!(!is_answered);
        }
        let answered = check_health_as(&hosting.device, &peer_address);

        prop_assert_eq!(answered, Ok(()));
    }

    #[test]
    fn test_serve_connection_property_one_link_serves_many_requests(
        request_count in 1_usize..10,
    ) {
        let answered = use_shared_peer_link(async |server| {
            for _ in 0..request_count {
                server.check_health().await?;
            }
            Ok(())
        });

        prop_assert_eq!(answered, Ok(()));
    }

    #[test]
    fn test_serve_connection_property_concurrent_streams_all_answer(
        request_count in 2_usize..8,
    ) {
        let answered = use_shared_peer_link(async |server| {
            let mut requests = JoinSet::new();
            for _ in 0..request_count {
                let client = server.clone();
                requests.spawn(async move { client.check_health().await });
            }
            let mut answered_count: usize = 0;
            while let Some(joined) = requests.join_next().await {
                let answer = joined.map_err(|problem| {
                    NodeError::ServerUnreachable(problem.to_string())
                })?;
                answer?;
                answered_count += 1;
            }
            Ok(answered_count)
        });

        prop_assert_eq!(answered, Ok(request_count));
    }

    #[test]
    fn test_serve_connection_property_signed_reads_match_the_loopback(
        _round in 0_u8..2,
    ) {
        let hosting = shared_hosting().map_err(fail)?;
        let peer_address =
            read_hosted_peer_address(&hosting.device).map_err(fail)?;

        let over_peer =
            read_group_over_peer_link(&hosting.device, &peer_address)
                .map_err(fail)?;
        let over_loopback =
            read_own_group(&hosting.device, hosting.port).map_err(fail)?;

        prop_assert_eq!(&over_peer.group.term, &over_loopback.group.term);
        prop_assert_eq!(over_peer.standing, over_loopback.standing);
    }
}
