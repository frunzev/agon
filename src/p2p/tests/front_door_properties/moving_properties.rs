use std::collections::VecDeque;
use std::io;
use std::net::{IpAddr, Ipv4Addr, UdpSocket};
use std::slice::from_ref;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::front_door::FrontDoor;
use orchestration_p2p::network::Network;
use orchestration_p2p::network_watch::watch_networks;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::surroundings::Surroundings;
use proptest::prelude::*;
use tokio::time::{advance, pause, resume, sleep, timeout};

use crate::any_secret::any_secret;
use crate::own_machine::inside_own_machine;
use crate::roads::MovingRoad;
use crate::town::{Machine, any_own_ip, build_runtime, hear_echo, open_pair};

const MOVING_CASES: u32 = 8;
const PATIENCE: Duration = Duration::from_secs(4);
const NOTICING_TIME: Duration = Duration::from_millis(300);
const NEXT_SEARCH: Duration = Duration::from_secs(26);
const WATCHING_TIME: Duration = Duration::from_secs(60);
const READING_INTERVAL: Duration = Duration::from_secs(2);
const FIRST_SEARCH_ENDED: Duration = Duration::from_secs(7);
const READINGS_BEFORE_MOVING: usize = 4;
const LONGEST_DATAGRAM: usize = 2048;

fn any_network() -> impl Strategy<Value = Network> {
    (any::<[u8; 2]>(), 8..=32_u8).prop_map(|([third, fourth], length)| {
        Network {
            own_ip: IpAddr::from(Ipv4Addr::new(192, 168, third, fourth)),
            prefix_length: length,
        }
    })
}

fn nowhere() -> Surroundings {
    Surroundings {
        networks: Vec::new(),
    }
}

fn read_one_after_another(
    readings: Vec<Vec<Network>>,
) -> impl Fn() -> io::Result<Vec<Network>> {
    let readings = Mutex::new(VecDeque::from(readings));
    move || {
        let mut readings =
            readings.lock().unwrap_or_else(PoisonError::into_inner);
        let is_last = readings.len() == 1;
        let reading = if is_last {
            readings.front().cloned()
        } else {
            readings.pop_front()
        };
        reading.ok_or_else(|| io::Error::other("no reading"))
    }
}

fn count_mail(socket: &UdpSocket) -> io::Result<usize> {
    socket.set_nonblocking(true)?;
    let mut mail_count = 0;
    while socket.recv(&mut [0; LONGEST_DATAGRAM]).is_ok() {
        mail_count += 1;
    }
    Ok(mail_count)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(MOVING_CASES))]

    #[test]
    fn test_connect_property_a_new_address_for_every_message_loses_none(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        ip in any_own_ip(),
        messages in prop::collection::vec("[a-z]{1,40}", 1..6),
    ) {
        let echoes = build_runtime()?.block_on(async {
            let (laptop, home) = open_pair(&laptop_secret, &home_secret, ip)?;
            home.start_echoing();
            let road = MovingRoad::build(home.place())
                .await
                .map_err(PeerError::Socket)?;
            let mut far_home = home.address.clone();
            far_home.direct_addresses = vec![road.entrance];
            let link = laptop.dial(&far_home).await?;
            let mut echoes = Vec::new();
            for message in &messages {
                road.move_on().await.map_err(PeerError::Socket)?;
                let talk = hear_echo(&link, message.as_bytes());
                let echo = timeout(PATIENCE, talk)
                    .await
                    .map_err(|_| PeerError::Unreachable)??;
                echoes.push(echo);
            }
            Ok::<_, PeerError>(echoes)
        })?;

        for (echo, message) in echoes.iter().zip(&messages) {
            prop_assert_eq!(echo, message.as_bytes());
        }
    }

    #[test]
    fn test_find_known_devices_property_a_moved_device_is_found_again(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        ip in any_own_ip(),
        move_count in 1_usize..4,
    ) {
        let echo = build_runtime()?.block_on(async {
            let (laptop, mut home) =
                open_pair(&laptop_secret, &home_secret, ip)?;
            let first_address = home.address.clone();
            for _ in 0..move_count {
                home = Machine::open(&home_secret, ip)?;
                home.endpoint.know_only(from_ref(&laptop.address))?;
                home.front_door.find_known_devices().await;
            }
            home.start_echoing();
            let link = laptop.dial(&first_address).await?;
            hear_echo(&link, b"found you").await
        })?;

        prop_assert_eq!(echo, b"found you");
    }

    #[test]
    fn test_watch_networks_property_a_new_network_is_used_and_told(
        home_secret in any_secret(),
        laptop_secret in any_secret(),
        ip in any_own_ip(),
    ) {
        let waiting_laptop = UdpSocket::bind((ip.to_canonical(), 0))?;
        let laptop_place = waiting_laptop.local_addr()?;
        let laptop = EndpointKeys::from_secret(&laptop_secret)
            .address_at(vec![laptop_place]);

        let mail_counts = build_runtime()?.block_on(async {
            let home = Machine::open_among(&home_secret, ip, nowhere())?;
            home.endpoint.know_only(&[laptop])?;
            let mut readings = vec![Vec::new(); READINGS_BEFORE_MOVING];
            readings.push(inside_own_machine().networks);
            let readings = read_one_after_another(readings);
            let front_door = home.front_door.clone();
            tokio::spawn(async move {
                watch_networks(&front_door, readings).await
            });
            sleep(NOTICING_TIME).await;
            pause();
            sleep(FIRST_SEARCH_ENDED).await;
            let before = count_mail(&waiting_laptop);
            sleep(READING_INTERVAL).await;
            resume();
            sleep(NOTICING_TIME).await;
            let after = count_mail(&waiting_laptop);
            Ok::<_, PeerError>((
                before.map_err(PeerError::Socket)?,
                after.map_err(PeerError::Socket)?,
            ))
        })?;

        prop_assert_eq!(mail_counts.0, 0);
        prop_assert!(mail_counts.1 > 0);
    }

    #[test]
    fn test_watch_networks_property_absent_devices_are_searched_again(
        home_secret in any_secret(),
        laptop_secret in any_secret(),
        ip in any_own_ip(),
    ) {
        let absent_laptop = UdpSocket::bind((ip.to_canonical(), 0))?;
        let laptop_place = absent_laptop.local_addr()?;
        let laptop = EndpointKeys::from_secret(&laptop_secret)
            .address_at(vec![laptop_place]);

        let mail_counts = build_runtime()?.block_on(async {
            let home = Machine::open(&home_secret, ip)?;
            home.endpoint.know_only(&[laptop])?;
            let front_door = home.front_door.clone();
            tokio::spawn(async move {
                let own_networks = inside_own_machine().networks;
                let readings = read_one_after_another(vec![own_networks]);
                watch_networks(&front_door, readings).await
            });
            sleep(NOTICING_TIME).await;
            let first = count_mail(&absent_laptop);
            pause();
            advance(NEXT_SEARCH).await;
            resume();
            sleep(NOTICING_TIME).await;
            let second = count_mail(&absent_laptop);
            Ok::<_, PeerError>((
                first.map_err(PeerError::Socket)?,
                second.map_err(PeerError::Socket)?,
            ))
        })?;

        prop_assert!(mail_counts.0 > 0);
        prop_assert!(mail_counts.1 > 0);
    }

    #[test]
    fn test_watch_networks_property_the_newest_networks_are_named(
        ip in any_own_ip(),
        readings in prop::collection::vec(
            prop::collection::vec(any_network(), 0..4),
            1..6,
        ),
    ) {
        let newest = readings.last().cloned().unwrap_or_default();

        let (places, port) = build_runtime()?.block_on(async {
            let front_door = FrontDoor::open(ip, &[], nowhere())?;
            let readings = read_one_after_another(readings);
            pause();
            let watching = watch_networks(&front_door, readings);
            let watched = timeout(WATCHING_TIME, watching).await;
            prop_assert!(watched.is_err());
            Ok((front_door.own_places(), front_door.place().port()))
        })?;

        let expected = Surroundings { networks: newest };
        prop_assert_eq!(places, expected.own_places(port));
    }

    #[test]
    fn test_watch_networks_property_a_failed_reading_ends_the_old_trust(
        ip in any_own_ip(),
        network in any_network(),
        good_reading_count in 0_usize..6,
        problem in "[a-z]{1,40}",
    ) {
        let reading_count = AtomicUsize::new(0);
        let read_until_failure = || {
            let earlier_count = reading_count.fetch_add(1, Ordering::Relaxed);
            if earlier_count < good_reading_count {
                Ok(vec![network])
            } else {
                Err(io::Error::other(problem.clone()))
            }
        };

        let (watched, is_still_trusted) = build_runtime()?.block_on(async {
            let surroundings = Surroundings { networks: vec![network] };
            let front_door = FrontDoor::open(ip, &[], surroundings)?;
            pause();
            let watching = watch_networks(&front_door, read_until_failure);
            let watched = timeout(WATCHING_TIME, watching).await;
            Ok::<_, PeerError>((watched, front_door.shares_network_with(network.own_ip)))
        })?;

        let Err(failure) = watched?;
        prop_assert_eq!(failure.to_string(), problem);
        prop_assert!(!is_still_trusted);
    }
}
