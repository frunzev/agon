use std::net::Ipv4Addr;
use std::ops::{Range, RangeInclusive};
use std::slice::from_ref;
use std::time::Duration;

use iroh_relay::RelayConfig;
use orchestration_core::device::RunnerLink;
use orchestration_core::peer_address::NO_COURIER;
use orchestration_p2p::courier::{RelayMap, RelayUrl, finds_room};
use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::front_door::FrontDoor;
use orchestration_p2p::peer_address::PeerAddress;
use orchestration_p2p::peer_connection::PeerConnection;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::surroundings::Surroundings;
use proptest::collection::vec;
use proptest::option;
use proptest::prelude::*;
use tokio::net::TcpListener;
use tokio::time::{sleep, timeout};

use crate::any_secret::any_secret;
use crate::linked_pair::on_another_network;
#[cfg(target_os = "linux")]
use crate::open_sockets::list_own_ips;
use crate::own_machine::{OWN_IP, inside_own_machine};
use crate::relay_post::RelayPost;
use crate::town::{ANY_PORT, Machine, build_runtime, hear_echo, pair};

const COURIER_CASES: u32 = 4;
const PATIENCE: Duration = Duration::from_secs(15);
const TALKING_PAUSE: Duration = Duration::from_millis(100);
const SILENCE: Duration = Duration::from_secs(2);
const LONGEST_MESSAGE: usize = 60_000;
const SLEEPING_MILLISECONDS: Range<u64> = 3_100..3_500;
const MESSAGE: &[u8] = b"still talking";
const LONGEST_QUEUE: usize = 64;
const TYPED_LETTERS: usize = 32;
const SHORT_LETTER: RangeInclusive<usize> = 0..=512;
const LONG_LETTER: Range<usize> = 513..1500;

pub fn any_two_secrets() -> impl Strategy<Value = [EndpointSecret; 2]> {
    [any_secret(), any_secret()].prop_filter(
        "two devices never have the same secret",
        |[laptop, home]| laptop != home,
    )
}

fn open_two(
    post: &RelayPost,
    [laptop_secret, home_secret]: &[EndpointSecret; 2],
    laptop_surroundings: Surroundings,
) -> Result<[Machine; 2], PeerError> {
    let laptop = post.open_machine(laptop_secret, laptop_surroundings)?;
    let home = post.open_machine(home_secret, inside_own_machine())?;
    pair(&laptop, &home)?;
    home.start_echoing();
    Ok([laptop, home])
}

async fn talk_until(
    link: &PeerConnection,
    expected_kind: RunnerLink,
) -> Result<(), PeerError> {
    loop {
        let echo = hear_echo(link, MESSAGE).await?;
        if echo != MESSAGE {
            return Err(PeerError::Unreachable);
        }
        if link.link_kind() == expected_kind {
            return Ok(());
        }
        sleep(TALKING_PAUSE).await;
    }
}

fn move_to(machine: &Machine, surroundings: Surroundings) {
    let networks = surroundings.networks;
    let _has_moved = machine.front_door.set_networks(networks);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(COURIER_CASES))]

    #[test]
    fn test_connect_property_two_networks_are_linked_through_the_relay(
        secrets in any_two_secrets(),
        messages in vec(
            vec(any::<u8>(), 0..LONGEST_MESSAGE),
            1..4,
        ),
    ) {
        let (echoes, link_kind) = build_runtime()?.block_on(async {
            let post = RelayPost::open().await?;
            let [laptop, home] =
                open_two(&post, &secrets, on_another_network())?;
            let link = laptop.dial(&home.address).await?;
            let mut echoes = Vec::new();
            for message in &messages {
                echoes.push(hear_echo(&link, message).await?);
            }
            Ok::<_, PeerError>((echoes, link.link_kind()))
        })?;

        prop_assert_eq!(link_kind, RunnerLink::OtherNetwork);
        prop_assert!(echoes == messages, "a message changed on the way");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn test_connect_property_a_courier_waits_where_its_door_waits(
        secrets in any_two_secrets(),
    ) {
        let own_ips = build_runtime()?.block_on(async {
            let post = RelayPost::open().await?;
            let [laptop, home] =
                open_two(&post, &secrets, on_another_network())?;
            let link = laptop.dial(&home.address).await?;
            hear_echo(&link, MESSAGE).await?;
            list_own_ips().map_err(PeerError::Socket)
        })?;

        prop_assert!(!own_ips.is_empty());
        for ip in own_ips {
            prop_assert!(ip.is_loopback(), "{ip} is open to other computers");
        }
    }

    #[test]
    fn test_connect_property_a_machine_is_reached_as_soon_as_it_wakes(
        secrets in any_two_secrets(),
        sleeping_milliseconds in SLEEPING_MILLISECONDS,
    ) {
        let echo = build_runtime()?.block_on(async {
            let [laptop_secret, home_secret] = &secrets;
            let post = RelayPost::open().await?;
            let elsewhere = on_another_network();
            let laptop = post.open_machine(laptop_secret, elsewhere)?;
            let home_keys = EndpointKeys::from_secret(home_secret);
            let home_address = home_keys.address_at(Vec::new());
            laptop.endpoint.know_only(from_ref(&home_address))?;

            let waking = async {
                sleep(Duration::from_millis(sleeping_milliseconds)).await;
                let nearby = inside_own_machine();
                let home = post.open_machine(home_secret, nearby)?;
                home.endpoint.know_only(from_ref(&laptop.address))?;
                home.start_echoing();
                Ok(home)
            };
            let (link, _home) =
                tokio::try_join!(laptop.dial(&home_address), waking)?;
            hear_echo(&link, MESSAGE).await
        })?;

        prop_assert_eq!(echo, MESSAGE);
    }

    #[test]
    fn test_connect_property_only_a_named_courier_is_called(
        secrets in any_two_secrets(),
    ) {
        let dialed = build_runtime()?.block_on(async {
            let post = RelayPost::open().await?;
            let [laptop, home] =
                open_two(&post, &secrets, on_another_network())?;
            let without_courier = PeerAddress {
                courier_public_key: NO_COURIER,
                ..home.address.clone()
            };
            laptop.endpoint.know_only(from_ref(&without_courier))?;
            Ok::<_, PeerError>(laptop.dial(&without_courier).await)
        })?;

        prop_assert!(matches!(dialed, Err(PeerError::Unreachable)));
    }

    #[test]
    fn test_set_networks_property_a_link_outlives_leaving_and_coming_home(
        secrets in any_two_secrets(),
    ) {
        let first_kind = build_runtime()?.block_on(async {
            let post = RelayPost::open().await?;
            let [laptop, home] =
                open_two(&post, &secrets, inside_own_machine())?;
            let link = laptop.dial(&home.address).await?;
            let first_kind = link.link_kind();
            for (surroundings, expected_kind) in [
                (on_another_network(), RunnerLink::OtherNetwork),
                (inside_own_machine(), RunnerLink::LocalNetwork),
            ] {
                move_to(&laptop, surroundings);
                laptop.front_door.find_known_devices().await;
                let settling = talk_until(&link, expected_kind);
                timeout(PATIENCE, settling)
                    .await
                    .map_err(|_| PeerError::Unreachable)??;
            }
            Ok::<_, PeerError>(first_kind)
        })?;

        prop_assert_eq!(first_kind, RunnerLink::LocalNetwork);
    }

    #[test]
    fn test_finds_room_property_a_copy_leaves_room_for_typed_keys(
        copied_lengths in vec(LONG_LETTER, LONGEST_QUEUE),
        typed_lengths in vec(SHORT_LETTER, 1..=TYPED_LETTERS),
    ) {
        let mut free_places = LONGEST_QUEUE;
        for length in copied_lengths {
            if finds_room(length, free_places) {
                free_places -= 1;
            }
        }
        prop_assert!(free_places < LONGEST_QUEUE);

        for length in typed_lengths {
            prop_assert!(finds_room(length, free_places));
            free_places -= 1;
        }
    }

    #[test]
    fn test_know_only_property_a_lone_machine_calls_no_relay(
        [device_secret, server_secret] in any_two_secrets(),
        far_secret in option::of(any_secret()),
    ) {
        let is_relay_called = build_runtime()?.block_on(async {
            let post = TcpListener::bind((Ipv4Addr::LOCALHOST, ANY_PORT));
            let post = post.await.map_err(PeerError::Socket)?;
            let place = post.local_addr().map_err(PeerError::Socket)?;
            let url = format!("http://{place}").parse::<RelayUrl>();
            let url = url.map_err(|_| PeerError::Unreachable)?;
            let nearby = inside_own_machine();
            let front_door = FrontDoor::open(OWN_IP, &[], nearby)?;
            let relays = RelayMap::from(RelayConfig::new(url, None));
            front_door.send_couriers_through(relays);
            let door = front_door.clone();
            let device = Machine::open_behind(door, &device_secret)?;
            let server = Machine::open_behind(front_door, &server_secret)?;

            let mut callers = vec![device.address.clone()];
            callers.extend(far_secret.as_ref().map(|secret| {
                EndpointKeys::from_secret(secret).address_at(Vec::new())
            }));
            server.endpoint.know_only(&callers)?;
            device.endpoint.know_only(from_ref(&server.address))?;
            let called = timeout(SILENCE, post.accept()).await;
            Ok::<_, PeerError>(called.is_ok())
        })?;

        prop_assert_eq!(is_relay_called, far_secret.is_some());
    }

    #[test]
    fn test_know_only_property_a_removed_device_is_cut_off_everywhere(
        secrets in any_two_secrets(),
    ) {
        let (echo, is_closed, dialed_again) =
            build_runtime()?.block_on(async {
                let post = RelayPost::open().await?;
                let [laptop, home] =
                    open_two(&post, &secrets, on_another_network())?;
                let link = laptop.dial(&home.address).await?;
                let echo = hear_echo(&link, MESSAGE).await?;

                home.endpoint.know_only(&[])?;

                let after = timeout(SILENCE, hear_echo(&link, MESSAGE)).await;
                let is_closed = !matches!(after, Ok(Ok(_)));
                let dialed_again = laptop.dial(&home.address).await;
                Ok::<_, PeerError>((echo, is_closed, dialed_again))
            })?;

        prop_assert_eq!(echo, MESSAGE);
        prop_assert!(is_closed);
        prop_assert!(dialed_again.is_err());
    }
}
