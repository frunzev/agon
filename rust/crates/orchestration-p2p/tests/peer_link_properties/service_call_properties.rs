use std::slice::from_ref;
use std::time::Duration;

use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::front_door::FrontDoor;
use orchestration_p2p::peer_address::PeerAddress;
use orchestration_p2p::peer_connection::PeerConnection;
use orchestration_p2p::peer_endpoint::PeerEndpoint;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::service_endpoint::ServiceEndpoint;
use proptest::prelude::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::time::timeout;

use crate::any_secret::any_secret;
use crate::own_machine::{OWN_IP, inside_own_machine, open_peer};
use crate::peer_link_properties::link_pair::build_runtime;

const CALL_CASES: u32 = 8;
const PATIENCE: Duration = Duration::from_secs(3);
const SERVICE_PROTOCOL: &[u8] = b"service/1";
const OTHER_PROTOCOL: &[u8] = b"service/2";

struct Host {
    device: PeerEndpoint,
    device_address: PeerAddress,
    service: ServiceEndpoint,
    service_address: PeerAddress,
}

fn open_host(
    device_secret: &EndpointSecret,
    service_secret: &EndpointSecret,
    guest: &PeerAddress,
) -> Result<Host, PeerError> {
    let front_door = FrontDoor::open(OWN_IP, &[], inside_own_machine())?;
    let places = vec![front_door.place()];
    let device = PeerEndpoint::open(&front_door, device_secret)?;
    let service = ServiceEndpoint::open(
        &front_door,
        service_secret,
        vec![SERVICE_PROTOCOL.to_vec()],
    )?;
    device.know_only(from_ref(guest))?;
    service.know_only(from_ref(guest))?;
    Ok(Host {
        device,
        device_address: EndpointKeys::from_secret(device_secret)
            .address_at(places.clone()),
        service,
        service_address: EndpointKeys::from_secret(service_secret)
            .address_at(places),
    })
}

async fn tell(
    from: &PeerConnection,
    to: &PeerConnection,
    words: &[u8],
) -> Result<Vec<u8>, PeerError> {
    let mut speaking = from.open_stream().await?;
    speaking.write_all(words).await.map_err(PeerError::Stream)?;
    speaking.shutdown().await.map_err(PeerError::Stream)?;
    let mut listening = to.accept_stream().await?;
    let mut heard = Vec::new();
    listening
        .read_to_end(&mut heard)
        .await
        .map_err(PeerError::Stream)?;
    Ok(heard)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CALL_CASES))]

    #[test]
    fn test_connect_to_service_property_calls_and_links_run_side_by_side(
        secrets in [any_secret(), any_secret(), any_secret()],
        to_service in prop::collection::vec(any::<u8>(), 1..200),
        to_device in prop::collection::vec(any::<u8>(), 1..200),
    ) {
        let [laptop_secret, device_secret, service_secret] = secrets;
        let (service_heard, device_heard, caller_key, laptop_key) =
            build_runtime()?.block_on(async {
                let (laptop, laptop_address) = open_peer(&laptop_secret)?;
                let host = open_host(
                    &device_secret,
                    &service_secret,
                    &laptop_address,
                )?;
                laptop.know_only(&[
                    host.device_address.clone(),
                    host.service_address.clone(),
                ])?;

                let (call, caller) = tokio::try_join!(
                    laptop.connect_to_service(
                        &host.service_address,
                        SERVICE_PROTOCOL,
                    ),
                    host.service.accept(),
                )?;
                let (mut dialed, mut answered) = tokio::try_join!(
                    laptop.connect(&host.device_address),
                    host.device.accept(),
                )?;
                let service_heard = tell(&call, &caller, &to_service).await?;
                dialed.sender.send_frame(&to_device).await?;
                let device_heard = answered.receiver.receive_frame().await?;
                Ok::<_, PeerError>((
                    service_heard,
                    device_heard,
                    caller.remote_public_key(),
                    laptop_address.endpoint_public_key,
                ))
            })?;

        prop_assert_eq!(service_heard, to_service);
        prop_assert_eq!(device_heard, Some(to_device));
        prop_assert_eq!(caller_key, laptop_key);
    }

    #[test]
    fn test_connect_to_service_property_an_unknown_service_is_never_called(
        secrets in [any_secret(), any_secret(), any_secret()],
    ) {
        let [laptop_secret, device_secret, service_secret] = secrets;
        let (called, visited) = build_runtime()?.block_on(async {
            let (laptop, laptop_address) = open_peer(&laptop_secret)?;
            let host =
                open_host(&device_secret, &service_secret, &laptop_address)?;
            laptop.know_only(from_ref(&host.device_address))?;
            let called = laptop
                .connect_to_service(&host.service_address, SERVICE_PROTOCOL)
                .await;
            let visited =
                timeout(Duration::ZERO, host.service.accept()).await;
            Ok::<_, PeerError>((called, visited.is_ok()))
        })?;

        prop_assert!(matches!(called, Err(PeerError::UnknownPeer)));
        prop_assert!(!visited);
    }

    #[test]
    fn test_connect_to_service_property_another_protocol_is_refused(
        secrets in [any_secret(), any_secret(), any_secret()],
        calls_the_device in any::<bool>(),
    ) {
        let [laptop_secret, device_secret, service_secret] = secrets;
        let called = build_runtime()?.block_on(async {
            let (laptop, laptop_address) = open_peer(&laptop_secret)?;
            let host =
                open_host(&device_secret, &service_secret, &laptop_address)?;
            let callee = if calls_the_device {
                &host.device_address
            } else {
                &host.service_address
            };
            laptop.know_only(from_ref(callee))?;
            let calling = laptop.connect_to_service(callee, OTHER_PROTOCOL);
            Ok::<_, PeerError>(timeout(PATIENCE, calling).await)
        })?;

        prop_assert!(matches!(called, Ok(Err(_))), "{called:?}");
    }

    #[test]
    fn test_connect_to_service_property_a_removed_service_hears_no_more(
        secrets in [any_secret(), any_secret(), any_secret()],
        words in prop::collection::vec(any::<u8>(), 1..200),
    ) {
        let [laptop_secret, device_secret, service_secret] = secrets;
        let (is_closed, heard) = build_runtime()?.block_on(async {
            let (laptop, laptop_address) = open_peer(&laptop_secret)?;
            let host =
                open_host(&device_secret, &service_secret, &laptop_address)?;
            laptop.know_only(from_ref(&host.service_address))?;
            let (call, caller) = tokio::try_join!(
                laptop.connect_to_service(
                    &host.service_address,
                    SERVICE_PROTOCOL,
                ),
                host.service.accept(),
            )?;
            laptop.know_only(from_ref(&host.device_address))?;
            let telling = tell(&call, &caller, &words);
            let heard = timeout(PATIENCE, telling).await;
            Ok::<_, PeerError>((call.is_closed(), heard))
        })?;

        prop_assert!(is_closed);
        prop_assert!(!matches!(heard, Ok(Ok(_))), "{heard:?}");
    }
}
