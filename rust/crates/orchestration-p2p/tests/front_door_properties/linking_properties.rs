use std::net::{IpAddr, UdpSocket};
use std::slice::from_ref;
use std::sync::Arc;
use std::time::Duration;

use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::front_door::FrontDoor;
use orchestration_p2p::peer_error::PeerError;
use proptest::prelude::*;
use tokio::task::yield_now;
use tokio::time::{Instant, pause};

use crate::any_secret::any_secret;
use crate::own_machine::inside_own_machine;
use crate::town::{
    Machine, TOWN_PROTOCOL, any_own_ip, build_runtime, hear_echo, open_pair,
};

const LINK_CASES: u32 = 8;
const LONGEST_MESSAGE: usize = 200_000;
const OLD_MESSAGE: &[u8] = b"before the move";
const NEW_MESSAGE: &[u8] = b"after the move";
const DIALING_LIMIT: Duration = Duration::from_secs(10);

async fn talk_to_two_identities(
    secrets: [EndpointSecret; 3],
    ip: IpAddr,
) -> Result<[([u8; 32], [u8; 32]); 3], PeerError> {
    let [laptop_secret, node_secret, server_secret] = secrets;
    let laptop = Machine::open(&laptop_secret, ip)?;
    let node = Machine::open(&node_secret, ip)?;
    let server =
        Machine::open_behind(node.front_door.clone(), &server_secret)?;
    let laptop_address = laptop.address.clone();
    let node_address = node.address.clone();
    let server_address = server.address.clone();
    laptop
        .endpoint
        .know_only(&[node_address.clone(), server_address.clone()])?;
    node.endpoint
        .know_only(&[laptop_address.clone(), server_address.clone()])?;
    server
        .endpoint
        .know_only(&[laptop_address, node_address.clone()])?;

    let to_node = laptop.dial(&node_address).await?;
    let to_server = laptop.dial(&server_address).await?;
    let inside_home = node.dial(&server_address).await?;

    let node_key = node_address.endpoint_public_key;
    let server_key = server_address.endpoint_public_key;
    Ok([
        (to_node.remote_public_key(), node_key),
        (to_server.remote_public_key(), server_key),
        (inside_home.remote_public_key(), server_key),
    ])
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(LINK_CASES))]

    #[test]
    fn test_connect_property_paired_devices_exchange_any_message(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        ip in any_own_ip(),
        message in prop::collection::vec(any::<u8>(), 0..LONGEST_MESSAGE),
    ) {
        let (echo, remote_key, home_key) = build_runtime()?.block_on(async {
            let (laptop, home) = open_pair(&laptop_secret, &home_secret, ip)?;
            home.start_echoing();
            let connection = laptop.dial(&home.address).await?;
            let echo = hear_echo(&connection, &message).await?;
            let remote_key = connection.remote_public_key();
            Ok::<_, PeerError>((
                echo,
                remote_key,
                home.address.endpoint_public_key,
            ))
        })?;

        prop_assert!(echo == message);
        prop_assert_eq!(remote_key, home_key);
    }

    #[test]
    fn test_connect_property_two_identities_share_one_port(
        secrets in [any_secret(), any_secret(), any_secret()],
        ip in any_own_ip(),
    ) {
        let proven_and_expected =
            build_runtime()?.block_on(talk_to_two_identities(secrets, ip))?;

        for (proven_key, expected_key) in proven_and_expected {
            prop_assert_eq!(proven_key, expected_key);
        }
    }

    #[test]
    fn test_connect_property_a_known_way_replaces_old_addresses(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        ip in any_own_ip(),
    ) {
        let old_socket = UdpSocket::bind((ip.to_canonical(), 0))?;
        let old_place = old_socket.local_addr()?;

        let echo = build_runtime()?.block_on(async {
            let (laptop, home) = open_pair(&laptop_secret, &home_secret, ip)?;
            laptop.start_echoing();
            home.start_echoing();
            let first_link = home.dial(&laptop.address).await?;
            hear_echo(&first_link, OLD_MESSAGE).await?;
            let mut old_address = home.address.clone();
            old_address.direct_addresses = vec![old_place];
            let second_link = laptop.dial(&old_address).await?;
            hear_echo(&second_link, NEW_MESSAGE).await
        })?;

        prop_assert_eq!(echo, NEW_MESSAGE);
    }

    #[test]
    fn test_connect_property_a_restarted_device_links_again(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        ip in any_own_ip(),
        restart_count in 1_usize..4,
    ) {
        let echo = build_runtime()?.block_on(async {
            let (mut laptop, home) =
                open_pair(&laptop_secret, &home_secret, ip)?;
            home.start_echoing();
            laptop.dial(&home.address).await?;
            for _ in 0..restart_count {
                let port = laptop.front_door.place().port();
                laptop.endpoint.close().await;
                drop(laptop);
                yield_now().await;
                let front_door =
                    FrontDoor::open(ip, &[port], inside_own_machine())?;
                laptop = Machine::open_behind(front_door, &laptop_secret)?;
                laptop.endpoint.know_only(from_ref(&home.address))?;
            }
            let link = laptop.dial(&home.address).await?;
            hear_echo(&link, NEW_MESSAGE).await
        })?;

        prop_assert_eq!(echo, NEW_MESSAGE);
    }

    #[test]
    fn test_connect_property_both_devices_may_dial_at_once(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        ip in any_own_ip(),
    ) {
        let (laptop_echo, home_echo) = build_runtime()?.block_on(async {
            let (laptop, home) = open_pair(&laptop_secret, &home_secret, ip)?;
            laptop.start_echoing();
            home.start_echoing();
            let (to_home, to_laptop) = tokio::try_join!(
                laptop.dial(&home.address),
                home.dial(&laptop.address),
            )?;
            tokio::try_join!(
                hear_echo(&to_home, OLD_MESSAGE),
                hear_echo(&to_laptop, NEW_MESSAGE),
            )
        })?;

        prop_assert_eq!(laptop_echo, OLD_MESSAGE);
        prop_assert_eq!(home_echo, NEW_MESSAGE);
    }

    #[test]
    fn test_connect_property_a_device_never_paired_is_not_dialed(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        ip in any_own_ip(),
    ) {
        let dialed = build_runtime()?.block_on(async {
            let laptop = Machine::open(&laptop_secret, ip)?;
            let home = Machine::open(&home_secret, ip)?;
            laptop.dial(&home.address).await
        });

        prop_assert!(matches!(dialed, Err(PeerError::UnknownPeer)));
    }

    #[test]
    fn test_connect_property_nobody_answers_for_an_absent_device(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        present_secrets in prop::collection::vec(any_secret(), 1..4),
        ip in any_own_ip(),
    ) {
        let silent_socket = UdpSocket::bind((ip.to_canonical(), 0))?;
        let silent_place = silent_socket.local_addr()?;

        let dialed = build_runtime()?.block_on(async {
            let laptop = Machine::open(&laptop_secret, ip)?;
            let mut absent = Machine::open(&home_secret, ip)?.address;
            absent.direct_addresses = vec![silent_place];
            let mut known = vec![absent.clone()];
            let mut present = Vec::new();
            for present_secret in &present_secrets {
                let machine = Machine::open(present_secret, ip)?;
                machine.endpoint.know_only(from_ref(&laptop.address))?;
                known.push(machine.address.clone());
                present.push(machine);
            }
            laptop.endpoint.know_only(&known)?;
            let endpoint = Arc::clone(&laptop.endpoint);
            let dialing = tokio::spawn(async move {
                endpoint.connect(&absent, TOWN_PROTOCOL).await
            });
            for machine in &present {
                laptop.dial(&machine.address).await?;
            }
            pause();
            dialing.await.map_err(|_| PeerError::EndpointClosed)?
        });

        prop_assert!(matches!(dialed, Err(PeerError::Unreachable)));
    }

    #[test]
    fn test_connect_property_an_absent_device_is_given_up_in_time(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        ip in any_own_ip(),
    ) {
        let silent_socket = UdpSocket::bind((ip.to_canonical(), 0))?;
        let silent_place = silent_socket.local_addr()?;

        let (dialed, waited) = build_runtime()?.block_on(async {
            let laptop = Machine::open(&laptop_secret, ip)?;
            let mut absent = Machine::open(&home_secret, ip)?.address;
            absent.direct_addresses = vec![silent_place];
            laptop.endpoint.know_only(from_ref(&absent))?;
            let started_at = Instant::now();
            let dialed = laptop.dial_in_vain(&absent).await;
            Ok::<_, PeerError>((dialed, started_at.elapsed()))
        })?;

        prop_assert!(matches!(dialed, Err(PeerError::Unreachable)));
        prop_assert!(waited <= DIALING_LIMIT);
    }
}
