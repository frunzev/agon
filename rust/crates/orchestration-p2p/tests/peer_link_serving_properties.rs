mod link_support;

use std::sync::Arc;

use link_support::{
    SecretKeyBytes, build_runtime, local_configuration, localhost_address_of,
};
use orchestration_p2p::peer_address::PeerAddress;
use orchestration_p2p::peer_endpoint::{
    APPLICATION_PROTOCOL_NAME, PeerEndpoint,
};
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::service_endpoint::ServiceEndpoint;
use proptest::prelude::*;
use tokio::io::AsyncWriteExt;
use tokio::sync::mpsc::unbounded_channel;

const ACCEPTING_SECRET: SecretKeyBytes = [31; 32];
const DIALING_SECRET: SecretKeyBytes = [37; 32];
const STRANGER_SECRET: SecretKeyBytes = [41; 32];
const SERVING_CASES: u32 = 3;
const MOST_STRANGERS: usize = 3;
const MOST_LINKS: usize = 3;
const WRONG_GREETING: [u8; 4] = *b"nope";

async fn greet_wrongly(address: &PeerAddress) -> Result<(), PeerError> {
    let configuration = local_configuration(STRANGER_SECRET);
    let stranger = ServiceEndpoint::bind(configuration, Vec::new()).await?;
    let connection =
        stranger.connect(address, APPLICATION_PROTOCOL_NAME).await?;
    let mut stream = connection.open_stream().await?;
    stream
        .write_all(&WRONG_GREETING)
        .await
        .map_err(PeerError::Stream)?;
    connection.closed().await;
    stranger.close().await;
    Ok(())
}

async fn count_served_links(
    stranger_count: usize,
    link_count: usize,
) -> Result<usize, PeerError> {
    let accepting =
        PeerEndpoint::bind(local_configuration(ACCEPTING_SECRET)).await?;
    let accepting = Arc::new(accepting);
    let dialing =
        PeerEndpoint::bind(local_configuration(DIALING_SECRET)).await?;
    let address = localhost_address_of(accepting.peer_address());
    let dialing_key = dialing.peer_address().endpoint_public_key;
    let (link_sender, mut served_links) = unbounded_channel();

    let serving = Arc::clone(&accepting).serve_links(move |link| {
        let _received = link_sender.send(link);
    });
    let dial_then_close = async {
        for _ in 0..stranger_count {
            greet_wrongly(&address).await?;
        }
        let mut served_count = 0;
        for _ in 0..link_count {
            let _dialed_link = dialing.connect(&address).await?;
            let served_link = served_links.recv().await;
            let is_dialing_peer = served_link.is_some_and(|link| {
                link.sender.remote_public_key() == dialing_key
            });
            served_count += usize::from(is_dialing_peer);
        }
        accepting.close().await;
        Ok::<usize, PeerError>(served_count)
    };
    let ((), served_count) = tokio::join!(serving, dial_then_close);

    dialing.close().await;
    served_count
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SERVING_CASES))]

    #[test]
    fn test_serve_links_property_serves_each_peer_until_closed(
        stranger_count in 0..=MOST_STRANGERS,
        link_count in 0..=MOST_LINKS,
    ) {
        let runtime = build_runtime()?;
        let serving = count_served_links(stranger_count, link_count);

        let served_count = runtime.block_on(serving)?;

        prop_assert_eq!(served_count, link_count);
    }
}
