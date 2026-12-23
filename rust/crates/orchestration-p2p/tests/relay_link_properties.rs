#[path = "link_support/endpoint_setup.rs"]
mod endpoint_setup;

use std::time::Duration;

use endpoint_setup::{SecretKeyBytes, build_runtime, local_configuration};
use iroh::endpoint::presets;
use iroh::{Endpoint, RelayMode, SecretKey};
use orchestration_core::device::RunnerLink;
use orchestration_p2p::peer_address::{PeerAddress, check_peer_address};
use orchestration_p2p::peer_configuration::{PeerConfiguration, RelayChoice};
use orchestration_p2p::peer_endpoint::{
    APPLICATION_PROTOCOL_NAME, PeerEndpoint,
};
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::service_endpoint::ServiceEndpoint;
use proptest::prelude::*;
use tokio::time::timeout;

const RELAY_CASES: u32 = 2;
const BINDING_CASES: u32 = 4;
const RELAY_LIMIT: Duration = Duration::from_secs(20);
const UNPARSABLE_RELAY_PATTERN: &str = "[a-z ]{0,24}";
const RELAY_URL_PATTERN: &str = "https://[a-z]{1,12}\\.example\\.org/";

async fn read_port_with_relay(
    secret_key: SecretKeyBytes,
    relay: RelayChoice,
) -> Result<u16, PeerError> {
    let configuration = PeerConfiguration {
        relay,
        ..local_configuration(secret_key)
    };
    let endpoint = ServiceEndpoint::bind(configuration, Vec::new()).await?;
    let port = endpoint.bound_ipv4_port();
    endpoint.close().await;
    port
}

async fn read_relayed_link_kind(
    answering_secret: SecretKeyBytes,
    dialing_secret: SecretKeyBytes,
) -> Result<RunnerLink, Box<dyn std::error::Error>> {
    let answering = Endpoint::builder(presets::Minimal)
        .secret_key(SecretKey::from_bytes(&answering_secret))
        .alpns(vec![APPLICATION_PROTOCOL_NAME.to_vec()])
        .relay_mode(RelayMode::Default)
        .clear_ip_transports()
        .bind()
        .await?;
    timeout(RELAY_LIMIT, answering.online()).await?;
    let relayed_address = PeerAddress {
        endpoint_public_key: *answering.id().as_bytes(),
        direct_addresses: Vec::new(),
        relay_url: answering
            .addr()
            .relay_urls()
            .next()
            .map(ToString::to_string),
    };
    let answer = tokio::spawn(async move {
        let connection = answering.accept().await?.await.ok()?;
        connection.closed().await;
        Some(())
    });

    let dialing = PeerEndpoint::bind(PeerConfiguration {
        relay: RelayChoice::Default,
        ..local_configuration(dialing_secret)
    })
    .await?;
    let link =
        timeout(RELAY_LIMIT, dialing.connect(&relayed_address)).await??;
    let link_kind = link.sender.link_kind();
    dialing.close().await;
    answer.await?.ok_or("the link was not answered")?;
    Ok(link_kind)
}

proptest! {
    #[test]
    fn test_check_peer_address_property_accepts_any_known_relay(
        secret_key in any::<SecretKeyBytes>(),
        relay_url in prop::option::of(RELAY_URL_PATTERN),
    ) {
        let public_key = SecretKey::from_bytes(&secret_key).public();
        let address = PeerAddress {
            endpoint_public_key: *public_key.as_bytes(),
            direct_addresses: Vec::new(),
            relay_url,
        };

        prop_assert!(check_peer_address(&address).is_ok());
    }

    #[test]
    fn test_check_peer_address_property_refuses_unparsable_relays(
        secret_key in any::<SecretKeyBytes>(),
        relay_url in UNPARSABLE_RELAY_PATTERN,
    ) {
        let public_key = SecretKey::from_bytes(&secret_key).public();
        let address = PeerAddress {
            endpoint_public_key: *public_key.as_bytes(),
            direct_addresses: Vec::new(),
            relay_url: Some(relay_url),
        };

        let is_refused = matches!(
            check_peer_address(&address),
            Err(PeerError::InvalidRelayUrl { .. })
        );
        prop_assert!(is_refused);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(BINDING_CASES))]

    #[test]
    fn test_bind_property_every_relay_choice_opens_a_port(
        secret_key in any::<SecretKeyBytes>(),
        relay_url in RELAY_URL_PATTERN,
    ) {
        let runtime = build_runtime()?;
        let every_relay_choice = [
            RelayChoice::Disabled,
            RelayChoice::Default,
            RelayChoice::Custom(relay_url),
        ];

        for relay in every_relay_choice {
            let binding = read_port_with_relay(secret_key, relay);
            let port = runtime.block_on(binding)?;

            prop_assert_ne!(port, 0);
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(RELAY_CASES))]

    #[test]
    fn test_link_kind_property_a_peer_without_addresses_is_relayed(
        answering_secret in any::<SecretKeyBytes>(),
        dialing_secret in any::<SecretKeyBytes>(),
    ) {
        let runtime = build_runtime()?;

        let link_kind = runtime
            .block_on(read_relayed_link_kind(answering_secret, dialing_secret))
            .map_err(|problem| TestCaseError::fail(problem.to_string()))?;

        prop_assert_eq!(link_kind, RunnerLink::Relay);
    }
}
