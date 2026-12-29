use std::sync::Arc;
use std::time::Duration;

use orchestration_core::device::{Device, DeviceRole};
use orchestration_core::peer_address::{NO_COURIER, PeerAddress};
use orchestration_node::link_point::LinkPoint;
use orchestration_node::node_error::NodeError;
use orchestration_node::peer_trust::{
    find_devices_with_peer_key, open_checked_link,
};
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_link::PeerLink;
use orchestration_security::identity::{
    DeviceIdentity, IDENTITY_SECRET_LENGTH,
};
use orchestration_security::peer_addresses::sign_peer_address;
use proptest::collection::vec;
use proptest::prelude::*;
use tokio::runtime::{Builder, Runtime};
use tokio::time::timeout;

use crate::support::entity_strategies::sample_time;
use crate::support::file_reader_samples::{
    READER_KEY, ReaderShape, build_device,
};
use crate::support::link_points::open_point;
use crate::support::peer_samples::any_secret;
use crate::support::test_device::{describe, fail};

const LINK_CASES: u32 = 2;
const LINK_LIMIT: Duration = Duration::from_secs(20);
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

async fn accept_one(answerer: Arc<LinkPoint>) -> bool {
    let endpoint = answerer.endpoint();
    let accepting = timeout(LINK_LIMIT, endpoint.accept()).await;
    matches!(accepting, Ok(Ok(_link)))
}

async fn open_within_limit(
    dialer: &LinkPoint,
    answerer: &Device,
) -> Result<Result<PeerLink, NodeError>, String> {
    let opening = timeout(LINK_LIMIT, open_checked_link(dialer, answerer));
    opening.await.map_err(describe)
}

async fn link_to_signed_answerer(
    seed: u8,
    answerer_secret: &EndpointSecret,
    dialer_secret: &EndpointSecret,
) -> Result<([u8; 32], [u8; 32]), String> {
    let answerer = Arc::new(open_point(answerer_secret).map_err(describe)?);
    let dialer = open_point(dialer_secret).map_err(describe)?;
    answerer.know_devices(vec![dialer.address()]);
    let answerer_address = answerer.address();
    let signed_key = answerer_address.endpoint_public_key;
    let device = sign_device_address(seed, &answerer_address)?;

    let answering = tokio::spawn(accept_one(answerer));
    let link = open_within_limit(&dialer, &device).await?;
    let link = link.map_err(describe)?;
    answering.await.map_err(describe)?;
    Ok((link.sender.remote_public_key(), signed_key))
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
        door_public_key: OTHER_KEY,
        courier_public_key: NO_COURIER,
        direct_addresses: Vec::new(),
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
        answerer_secret in any_secret(),
        dialer_secret in any_secret(),
    ) {
        prop_assume!(answerer_secret != dialer_secret);
        let runtime = build_runtime().map_err(fail)?;

        let linking =
            link_to_signed_answerer(seed, &answerer_secret, &dialer_secret);
        let (reached_key, signed_key) =
            runtime.block_on(linking).map_err(fail)?;

        prop_assert_eq!(reached_key, signed_key);
    }

    #[test]
    fn test_open_checked_link_property_an_unsigned_device_is_refused(
        seed in 1_u8..200,
        dialer_secret in any_secret(),
    ) {
        let runtime = build_runtime().map_err(fail)?;
        let mut device =
            build_claimant(seed, true, true).map_err(fail)?;
        device.peer_address = None;

        let opened = runtime.block_on(async {
            let dialer = open_point(&dialer_secret).map_err(describe)?;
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
