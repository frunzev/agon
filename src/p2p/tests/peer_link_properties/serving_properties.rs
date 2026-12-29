use std::slice::from_ref;
use std::sync::Arc;
use std::time::Duration;

use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_endpoint::APPLICATION_PROTOCOL_NAME;
use orchestration_p2p::peer_error::PeerError;
use proptest::prelude::*;
use tokio::sync::mpsc::unbounded_channel;
use tokio::time::timeout;

use crate::any_secret::any_secret;
use crate::own_machine::open_peer;
use crate::peer_link_properties::link_pair::{
    build_runtime, open_plain_caller,
};

const SERVING_CASES: u32 = 4;
const PATIENCE: Duration = Duration::from_secs(3);

async fn count_served_links(
    silent_secrets: &[EndpointSecret],
    dialing_secret: &EndpointSecret,
    answering_secret: &EndpointSecret,
    link_count: usize,
) -> Result<usize, PeerError> {
    let (answering, answering_address) = open_peer(answering_secret)?;
    let (dialing, dialing_address) = open_peer(dialing_secret)?;
    dialing.know_only(from_ref(&answering_address))?;
    let dialing_key = dialing_address.endpoint_public_key;
    let mut paired = vec![dialing_address];
    let mut silent_callers = Vec::new();
    for silent_secret in silent_secrets {
        let (caller, caller_address) = open_plain_caller(silent_secret)?;
        caller.know_only(from_ref(&answering_address))?;
        paired.push(caller_address);
        silent_callers.push(caller);
    }
    answering.know_only(&paired)?;

    let answering = Arc::new(answering);
    let (link_sender, mut served_links) = unbounded_channel();
    let serving = Arc::clone(&answering).serve_links(move |link| {
        let _received = link_sender.send(link);
    });
    let visiting = async {
        let mut silent_connections = Vec::new();
        for caller in &silent_callers {
            let connection = caller
                .connect(&answering_address, APPLICATION_PROTOCOL_NAME)
                .await?;
            silent_connections.push(connection);
        }
        let mut served_count = 0;
        for _ in 0..link_count {
            let _dialed_link = dialing.connect(&answering_address).await?;
            let served_link = timeout(PATIENCE, served_links.recv()).await;
            let is_dialing_peer = served_link.is_ok_and(|link| {
                link.is_some_and(|link| {
                    link.sender.remote_public_key() == dialing_key
                })
            });
            served_count += usize::from(is_dialing_peer);
        }
        answering.close().await;
        Ok::<usize, PeerError>(served_count)
    };
    let ((), served_count) = tokio::join!(serving, visiting);
    served_count
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SERVING_CASES))]

    #[test]
    fn test_serve_links_property_each_peer_is_served_until_closed(
        silent_secrets in prop::collection::vec(any_secret(), 0..20),
        dialing_secret in any_secret(),
        answering_secret in any_secret(),
        link_count in 0_usize..4,
    ) {
        let served_count = build_runtime()?.block_on(count_served_links(
            &silent_secrets,
            &dialing_secret,
            &answering_secret,
            link_count,
        ))?;

        prop_assert_eq!(served_count, link_count);
    }
}
