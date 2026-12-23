mod link_support;

use link_support::{
    SecretKeyBytes, build_runtime, local_configuration, localhost_address_of,
};
use orchestration_p2p::peer_endpoint::{
    APPLICATION_PROTOCOL_NAME, PeerEndpoint,
};
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::peer_link::PeerLink;
use orchestration_p2p::service_endpoint::ServiceEndpoint;
use proptest::prelude::*;
use tokio::io::AsyncWriteExt;

const ACCEPTING_SECRET: SecretKeyBytes = [23; 32];
const DIALING_SECRET: SecretKeyBytes = [29; 32];
const GREETING_CASES: u32 = 16;
const LINK_GREETING: [u8; 4] = *b"link";

async fn answer_greeting(greeting: [u8; 4]) -> Result<PeerLink, PeerError> {
    let accepting =
        PeerEndpoint::bind(local_configuration(ACCEPTING_SECRET)).await?;
    let dialing =
        ServiceEndpoint::bind(local_configuration(DIALING_SECRET), Vec::new())
            .await?;
    let accepting_address = localhost_address_of(accepting.peer_address());

    let greet = async {
        let connection = dialing
            .connect(&accepting_address, APPLICATION_PROTOCOL_NAME)
            .await?;
        let mut stream = connection.open_stream().await?;
        stream
            .write_all(&greeting)
            .await
            .map_err(PeerError::Stream)?;
        Ok::<_, PeerError>((connection, stream))
    };
    let (answered, greeted) = tokio::join!(accepting.accept(), greet);

    dialing.close().await;
    accepting.close().await;
    greeted?;
    answered
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GREETING_CASES))]

    #[test]
    fn test_answer_property_only_the_link_greeting_opens_a_link(
        greeting in prop_oneof![
            1 => Just(LINK_GREETING),
            3 => any::<[u8; 4]>(),
        ],
    ) {
        let runtime = build_runtime()?;

        let answered = runtime.block_on(answer_greeting(greeting));

        if greeting == LINK_GREETING {
            prop_assert!(answered.is_ok(), "{answered:?}");
        } else {
            let is_refused =
                matches!(answered, Err(PeerError::UnexpectedGreeting));
            prop_assert!(is_refused, "{answered:?}");
        }
    }
}
