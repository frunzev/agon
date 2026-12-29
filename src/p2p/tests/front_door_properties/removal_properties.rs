use std::net::IpAddr;
use std::slice::from_ref;
use std::time::Duration;

use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_connection::{PeerConnection, PeerStream};
use orchestration_p2p::peer_error::PeerError;
use proptest::prelude::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::time::timeout;

use crate::any_secret::any_secret;
use crate::town::{Machine, any_own_ip, build_runtime, hear_echo, pair};

const REMOVAL_CASES: u32 = 8;
const PATIENCE: Duration = Duration::from_secs(3);
const MESSAGE: &[u8] = b"still here";

#[derive(Debug, PartialEq, Eq)]
struct AfterRemoval {
    are_old_links_closed: bool,
    next_guest_key: Option<[u8; 32]>,
    is_friend_linked: bool,
}

async fn remove_a_linked_device(
    secrets: [EndpointSecret; 3],
    ip: IpAddr,
    taken_count: usize,
    waiting_count: usize,
) -> Result<(AfterRemoval, [u8; 32]), PeerError> {
    let [home_secret, laptop_secret, friend_secret] = secrets;
    let home = Machine::open(&home_secret, ip)?;
    let laptop = Machine::open(&laptop_secret, ip)?;
    let friend = Machine::open(&friend_secret, ip)?;
    laptop.endpoint.know_only(from_ref(&home.address))?;
    friend.endpoint.know_only(from_ref(&home.address))?;
    home.endpoint
        .know_only(&[laptop.address.clone(), friend.address.clone()])?;

    let mut dialed_links = Vec::new();
    let mut taken_links = Vec::new();
    for _ in 0..taken_count {
        dialed_links.push(laptop.dial(&home.address).await?);
        taken_links.push(home.endpoint.accept().await?);
    }
    for _ in 0..waiting_count {
        dialed_links.push(laptop.dial(&home.address).await?);
    }
    let friend_link = friend.dial(&home.address).await?;

    home.endpoint.know_only(from_ref(&friend.address))?;

    let are_old_links_closed =
        taken_links.iter().all(PeerConnection::is_closed);
    let next_guest = timeout(PATIENCE, home.endpoint.accept()).await;
    let next_guest_key = match next_guest {
        Ok(Ok(guest)) => Some(guest.remote_public_key()),
        _ => None,
    };
    let after_removal = AfterRemoval {
        are_old_links_closed,
        next_guest_key,
        is_friend_linked: !friend_link.is_closed(),
    };
    Ok((after_removal, friend.address.endpoint_public_key))
}

struct Conversation {
    link: PeerConnection,
    speaking: PeerStream,
    hearing: PeerStream,
}

async fn start_conversation(
    laptop: &Machine,
    home: &Machine,
) -> Result<Conversation, PeerError> {
    pair(laptop, home)?;
    let link = laptop.dial(&home.address).await?;
    let guest = home.endpoint.accept().await?;
    let mut speaking = link.open_stream().await?;
    speaking
        .write_all(MESSAGE)
        .await
        .map_err(PeerError::Stream)?;
    let mut hearing = guest.accept_stream().await?;
    let mut heard = [0; MESSAGE.len()];
    hearing
        .read_exact(&mut heard)
        .await
        .map_err(PeerError::Stream)?;
    Ok(Conversation {
        link,
        speaking,
        hearing,
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REMOVAL_CASES))]

    #[test]
    fn test_know_only_property_a_removed_device_loses_every_link(
        secrets in [any_secret(), any_secret(), any_secret()],
        ip in any_own_ip(),
        taken_count in 0_usize..4,
        waiting_count in 0_usize..4,
    ) {
        let removing =
            remove_a_linked_device(secrets, ip, taken_count, waiting_count);

        let (after_removal, friend_key) =
            build_runtime()?.block_on(removing)?;

        let expected = AfterRemoval {
            are_old_links_closed: true,
            next_guest_key: Some(friend_key),
            is_friend_linked: true,
        };
        prop_assert_eq!(after_removal, expected);
    }

    #[test]
    fn test_open_property_one_key_has_only_one_endpoint_at_a_time(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        ip in any_own_ip(),
    ) {
        let (second_problem, echo) = build_runtime()?.block_on(async {
            let laptop = Machine::open(&laptop_secret, ip)?;
            let home = Machine::open(&home_secret, ip)?;
            let front_door = home.front_door.clone();
            let second =
                Machine::open_behind(front_door.clone(), &home_secret);

            home.endpoint.close().await;
            let reopened = Machine::open_behind(front_door, &home_secret)?;
            home.endpoint.close().await;
            pair(&laptop, &reopened)?;
            reopened.start_echoing();
            let link = laptop.dial(&reopened.address).await?;
            let echo = hear_echo(&link, MESSAGE).await?;
            Ok::<_, PeerError>((second.err(), echo))
        })?;

        prop_assert!(matches!(second_problem, Some(PeerError::KeyInUse)));
        prop_assert_eq!(echo, MESSAGE);
    }

    #[test]
    fn test_know_only_property_removal_ends_every_conversation(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        ip in any_own_ip(),
    ) {
        let answer = build_runtime()?.block_on(async {
            let laptop = Machine::open(&laptop_secret, ip)?;
            let home = Machine::open(&home_secret, ip)?;
            let Conversation { mut speaking, mut hearing, link: _link } =
                start_conversation(&laptop, &home).await?;

            home.endpoint.know_only(&[])?;

            let _is_sent = speaking.write_all(MESSAGE).await;
            let mut heard = [0; MESSAGE.len()];
            let answering = hearing.read_exact(&mut heard);
            Ok::<_, PeerError>(timeout(PATIENCE, answering).await)
        })?;

        prop_assert!(matches!(answer, Ok(Err(_))), "{answer:?}");
    }

    #[test]
    fn test_accept_stream_property_a_link_lasts_as_long_as_its_conversation(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        ip in any_own_ip(),
    ) {
        let (heard, is_closed) = build_runtime()?.block_on(async {
            let laptop = Machine::open(&laptop_secret, ip)?;
            let home = Machine::open(&home_secret, ip)?;
            let Conversation { mut speaking, mut hearing, link } =
                start_conversation(&laptop, &home).await?;

            speaking.write_all(MESSAGE).await.map_err(PeerError::Stream)?;
            let mut heard = [0; MESSAGE.len()];
            let answering = hearing.read_exact(&mut heard).await;
            answering.map_err(PeerError::Stream)?;
            drop(hearing);

            let is_closed = timeout(PATIENCE, link.closed()).await.is_ok();
            Ok::<_, PeerError>((heard, is_closed))
        })?;

        prop_assert_eq!(heard.as_slice(), MESSAGE);
        prop_assert!(is_closed);
    }
}
