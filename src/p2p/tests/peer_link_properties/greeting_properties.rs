use std::slice::from_ref;
use std::time::Duration;

use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_endpoint::APPLICATION_PROTOCOL_NAME;
use orchestration_p2p::peer_error::PeerError;
use proptest::prelude::*;
use tokio::io::AsyncWriteExt;
use tokio::time::timeout;

use crate::any_secret::any_secret;
use crate::own_machine::open_peer;
use crate::peer_link_properties::link_pair::{
    build_runtime, open_plain_caller,
};

const GREETING_CASES: u32 = 8;
const LINK_GREETING: [u8; 4] = *b"link";
const QUIET_TIME: Duration = Duration::from_millis(300);

async fn opens_a_link(
    caller_secret: &EndpointSecret,
    answering_secret: &EndpointSecret,
    greeting: [u8; 4],
) -> Result<bool, PeerError> {
    let (caller, caller_address) = open_plain_caller(caller_secret)?;
    let (answering, answering_address) = open_peer(answering_secret)?;
    caller.know_only(from_ref(&answering_address))?;
    answering.know_only(from_ref(&caller_address))?;

    let connection = caller
        .connect(&answering_address, APPLICATION_PROTOCOL_NAME)
        .await?;
    let mut stream = connection.open_stream().await?;
    stream
        .write_all(&greeting)
        .await
        .map_err(PeerError::Stream)?;

    let answered = timeout(QUIET_TIME, answering.accept()).await;
    let Ok(link) = answered else {
        return Ok(false);
    };
    let caller_key = caller_address.endpoint_public_key;
    Ok(link?.sender.remote_public_key() == caller_key)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GREETING_CASES))]

    #[test]
    fn test_accept_property_only_the_link_greeting_opens_a_link(
        caller_secret in any_secret(),
        answering_secret in any_secret(),
        greeting in prop_oneof![
            Just(LINK_GREETING),
            any::<[u8; 4]>(),
        ],
    ) {
        let is_opened = build_runtime()?.block_on(opens_a_link(
            &caller_secret,
            &answering_secret,
            greeting,
        ))?;

        prop_assert_eq!(is_opened, greeting == LINK_GREETING);
    }
}
