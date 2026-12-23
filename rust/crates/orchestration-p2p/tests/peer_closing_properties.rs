mod link_support;

use link_support::{
    SecretKeyBytes, build_runtime, local_configuration, localhost_address_of,
};
use orchestration_p2p::peer_endpoint::PeerEndpoint;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::service_endpoint::ServiceEndpoint;
use proptest::prelude::*;

const CLOSING_CASES: u32 = 8;
const ANSWERING_SECRET: SecretKeyBytes = [51; 32];
const CLOSING_PROTOCOL: &[u8] = b"agents-orchestration/closing-test/1";

async fn read_closed_states(
    dialing_secret: SecretKeyBytes,
) -> Result<[bool; 2], PeerError> {
    let answering = ServiceEndpoint::bind(
        local_configuration(ANSWERING_SECRET),
        vec![CLOSING_PROTOCOL.to_vec()],
    )
    .await?;
    let dialing =
        ServiceEndpoint::bind(local_configuration(dialing_secret), Vec::new())
            .await?;
    let address = answering.peer_address();
    let (_answered, dialed) = tokio::try_join!(
        answering.accept(),
        dialing.connect(&address, CLOSING_PROTOCOL),
    )?;

    let is_closed_at_first = dialed.is_closed();
    dialed.close();
    let is_closed_at_last = dialed.is_closed();

    dialing.close().await;
    answering.close().await;
    Ok([is_closed_at_first, is_closed_at_last])
}

async fn close_answered_and_lost_links(
    dialing_secret: SecretKeyBytes,
) -> Result<[Result<(), PeerError>; 2], PeerError> {
    let answering =
        PeerEndpoint::bind(local_configuration(ANSWERING_SECRET)).await?;
    let dialing =
        PeerEndpoint::bind(local_configuration(dialing_secret)).await?;
    let address = localhost_address_of(answering.peer_address());
    let (answered, dialed) =
        tokio::try_join!(answering.accept(), dialing.connect(&address))?;
    let (answered_closing, _dialed_closing) =
        tokio::join!(answered.sender.close(), dialed.sender.close());

    let (_answered, lost) =
        tokio::try_join!(answering.accept(), dialing.connect(&address))?;
    dialing.close().await;
    let lost_closing = lost.sender.close().await;

    answering.close().await;
    Ok([answered_closing, lost_closing])
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CLOSING_CASES))]

    #[test]
    fn test_is_closed_property_turns_true_once_closed(
        dialing_secret in any::<SecretKeyBytes>(),
    ) {
        let runtime = build_runtime()?;

        let states = runtime.block_on(read_closed_states(dialing_secret))?;

        prop_assert_eq!(states, [false, true]);
    }

    #[test]
    fn test_close_property_only_an_answered_link_is_acknowledged(
        dialing_secret in any::<SecretKeyBytes>(),
    ) {
        let runtime = build_runtime()?;

        let [answered_closing, lost_closing] = runtime
            .block_on(close_answered_and_lost_links(dialing_secret))?;

        prop_assert!(answered_closing.is_ok(), "{answered_closing:?}");
        let is_reported = matches!(
            lost_closing,
            Err(PeerError::CloseNotAcknowledged(_))
        );
        prop_assert!(is_reported, "{lost_closing:?}");
    }
}
