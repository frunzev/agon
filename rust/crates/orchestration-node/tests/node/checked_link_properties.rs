use std::sync::Arc;
use std::time::Duration;

use orchestration_core::device::{Device, DeviceRole};
use orchestration_core::peer_address::PeerAddress;
use orchestration_node::node_error::NodeError;
use orchestration_node::peer_trust::{
    find_devices_with_peer_key, open_checked_link,
};
use orchestration_p2p::peer_address::add_same_machine_addresses;
use orchestration_p2p::peer_configuration::{PeerConfiguration, RelayChoice};
use orchestration_p2p::peer_endpoint::PeerEndpoint;
use orchestration_p2p::peer_link::PeerLink;
use orchestration_security::identity::{
    DeviceIdentity, IDENTITY_SECRET_LENGTH,
};
use orchestration_security::peer_addresses::sign_peer_address;
use proptest::array::uniform32;
use proptest::collection::vec;
use proptest::prelude::*;
use tokio::runtime::{Builder, Runtime};
use tokio::time::timeout;

use crate::support::entity_strategies::sample_time;
use crate::support::file_reader_samples::{
    READER_KEY, ReaderShape, build_device,
};
use crate::support::test_device::{describe, fail};

const LINK_CASES: u32 = 4;
const LINK_LIMIT: Duration = Duration::from_secs(20);
const QUIET_PERIOD: Duration = Duration::from_secs(2);
const LINK_WORKER_THREADS: usize = 2;
const OTHER_KEY: [u8; 32] = [43; 32];
const MOST_CLAIMANTS: usize = 6;

fn build_runtime() -> Result<Runtime, String> {
    Builder::new_multi_thread()
        .worker_threads(LINK_WORKER_THREADS)
        .enable_all()
        .build()
        .map_err(describe)
}

async fn bind_endpoint(secret_key: [u8; 32]) -> Result<PeerEndpoint, String> {
    let configuration = PeerConfiguration {
        secret_key,
        relay: RelayChoice::Disabled,
    };
    PeerEndpoint::bind(configuration).await.map_err(describe)
}

fn sign_device_address(
    seed: u8,
    address: &PeerAddress,
) -> Result<Device, String> {
    let shape = ReaderShape {
        role: DeviceRole::Runner,
        revoked: false,
        in_workspace: true,
        signs_address: true,
    };
    let mut device = build_device(shape, seed)?;
    let secret = [seed; IDENTITY_SECRET_LENGTH];
    let identity =
        DeviceIdentity::from_secret_bytes(&secret).map_err(describe)?;
    let signed = sign_peer_address(&identity, address, sample_time());
    device.peer_address = Some(signed);
    Ok(device)
}

async fn accept_one(endpoint: Arc<PeerEndpoint>) -> bool {
    let accepting = timeout(LINK_LIMIT, endpoint.accept()).await;
    matches!(accepting, Ok(Ok(_link)))
}

async fn watch_quietly(endpoint: Arc<PeerEndpoint>) -> bool {
    let accepting = timeout(QUIET_PERIOD, endpoint.accept()).await;
    matches!(accepting, Ok(Ok(_link)))
}

async fn open_within_limit(
    dialer: &PeerEndpoint,
    answerer: &Device,
) -> Result<Result<PeerLink, NodeError>, String> {
    let opening = timeout(LINK_LIMIT, open_checked_link(dialer, answerer));
    opening.await.map_err(describe)
}

async fn link_to_signed_answerer(
    seed: u8,
    answerer_secret: [u8; 32],
    dialer_secret: [u8; 32],
) -> Result<([u8; 32], [u8; 32]), String> {
    let answerer = Arc::new(bind_endpoint(answerer_secret).await?);
    let dialer = bind_endpoint(dialer_secret).await?;
    let answerer_address = add_same_machine_addresses(answerer.peer_address());
    let signed_key = answerer_address.endpoint_public_key;
    let device = sign_device_address(seed, &answerer_address)?;

    let answering = tokio::spawn(accept_one(answerer));
    let link = open_within_limit(&dialer, &device).await?;
    let link = link.map_err(describe)?;
    answering.await.map_err(describe)?;
    Ok((link.sender.remote_public_key(), signed_key))
}

#[derive(Clone, Copy, Debug)]
struct SwapSecrets {
    answerer: [u8; 32],
    attacker: [u8; 32],
    dialer: [u8; 32],
}

async fn open_swapped_answerer(
    seed: u8,
    secrets: SwapSecrets,
) -> Result<(Result<PeerLink, NodeError>, bool), String> {
    let answerer = bind_endpoint(secrets.answerer).await?;
    let attacker = Arc::new(bind_endpoint(secrets.attacker).await?);
    let dialer = bind_endpoint(secrets.dialer).await?;
    let answerer_address = add_same_machine_addresses(answerer.peer_address());
    let mut device = sign_device_address(seed, &answerer_address)?;
    let signed = device.peer_address.as_mut().ok_or("no signed address")?;
    signed.address = add_same_machine_addresses(attacker.peer_address());

    let watching = tokio::spawn(watch_quietly(attacker));
    let opened = open_within_limit(&dialer, &device).await?;
    let is_attacker_reached = watching.await.map_err(describe)?;
    Ok((opened, is_attacker_reached))
}

fn build_claimant(
    seed: u8,
    signs_address: bool,
    claims_key: bool,
) -> Result<Device, String> {
    let shape = ReaderShape {
        role: DeviceRole::Client,
        revoked: false,
        in_workspace: true,
        signs_address,
    };
    let mut device = build_device(shape, seed)?;
    if claims_key {
        return Ok(device);
    }
    let address = PeerAddress {
        endpoint_public_key: OTHER_KEY,
        direct_addresses: Vec::new(),
        relay_url: None,
    };
    let signed_device = sign_device_address(seed, &address)?;
    device.peer_address = signed_device.peer_address;
    Ok(device)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(LINK_CASES))]

    #[test]
    fn test_open_checked_link_property_links_only_to_the_signed_key(
        seed in 1_u8..200,
        answerer_secret in uniform32(any::<u8>()),
        dialer_secret in uniform32(any::<u8>()),
    ) {
        prop_assume!(answerer_secret != dialer_secret);
        let runtime = build_runtime().map_err(fail)?;

        let linking =
            link_to_signed_answerer(seed, answerer_secret, dialer_secret);
        let (reached_key, signed_key) =
            runtime.block_on(linking).map_err(fail)?;

        prop_assert_eq!(reached_key, signed_key);
    }

    #[test]
    fn test_open_checked_link_property_a_swapped_key_is_never_dialed(
        seed in 1_u8..200,
        answerer_secret in uniform32(any::<u8>()),
        attacker_secret in uniform32(any::<u8>()),
        dialer_secret in uniform32(any::<u8>()),
    ) {
        let secrets = SwapSecrets {
            answerer: answerer_secret,
            attacker: attacker_secret,
            dialer: dialer_secret,
        };
        prop_assume!(answerer_secret != attacker_secret);
        prop_assume!(dialer_secret != attacker_secret);
        prop_assume!(dialer_secret != answerer_secret);
        let runtime = build_runtime().map_err(fail)?;

        let opening = open_swapped_answerer(seed, secrets);
        let (opened, is_attacker_reached) =
            runtime.block_on(opening).map_err(fail)?;

        let is_refused =
            matches!(opened, Err(NodeError::UntrustedPeerAddress(_)));
        prop_assert!(is_refused, "{:?}", opened);
        prop_assert!(!is_attacker_reached);
    }

    #[test]
    fn test_open_checked_link_property_an_unsigned_device_is_refused(
        seed in 1_u8..200,
        dialer_secret in uniform32(any::<u8>()),
    ) {
        let runtime = build_runtime().map_err(fail)?;
        let mut device =
            build_claimant(seed, true, true).map_err(fail)?;
        device.peer_address = None;

        let opened = runtime.block_on(async {
            let dialer = bind_endpoint(dialer_secret).await?;
            open_within_limit(&dialer, &device).await
        });

        let opened = opened.map_err(fail)?;
        let is_refused =
            matches!(opened, Err(NodeError::UntrustedPeerAddress(_)));
        prop_assert!(is_refused, "{:?}", opened);
    }

    #[test]
    fn test_find_devices_with_peer_key_property_only_signed_claims_match(
        claims in vec((any::<bool>(), any::<bool>()), 0..=MOST_CLAIMANTS),
    ) {
        let mut devices = Vec::new();
        let mut expected_ids = Vec::new();
        for (index, (signs_address, claims_key)) in claims.iter().enumerate()
        {
            let seed = u8::try_from(index + 1).map_err(fail)?;
            let device = build_claimant(seed, *signs_address, *claims_key)
                .map_err(fail)?;
            if *signs_address && *claims_key {
                expected_ids.push(device.id.clone());
            }
            devices.push(device);
        }

        let found = find_devices_with_peer_key(&devices, &READER_KEY);

        let mut found_ids = Vec::new();
        for device in found {
            found_ids.push(device.id.clone());
        }
        prop_assert_eq!(found_ids, expected_ids);
    }
}
