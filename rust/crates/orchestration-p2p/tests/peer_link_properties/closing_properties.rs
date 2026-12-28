use std::slice::from_ref;
use std::time::Duration;

use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::front_door::FrontDoor;
use orchestration_p2p::peer_address::PeerAddress;
use orchestration_p2p::peer_endpoint::PeerEndpoint;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::surroundings::{NetworkReach, Surroundings};
use proptest::prelude::*;
use tokio::task::spawn_blocking;
use tokio::time::{sleep, timeout};

use crate::any_secret::any_secret;
use crate::own_machine::{OWN_IP, open_peer};
use crate::peer_link_properties::link_pair::{
    LinkedPeers, build_runtime, link_two_peers,
};

const CLOSING_CASES: u32 = 4;
const PATIENCE: Duration = Duration::from_secs(3);
const ARRIVAL_TIME: Duration = Duration::from_millis(300);
const FORGETTING_TIME: Duration = Duration::from_secs(1);
const WELCOME: &[u8] = b"welcome";

async fn close_answered_link(
    dialing_secret: &EndpointSecret,
    answering_secret: &EndpointSecret,
) -> Result<(), PeerError> {
    let LinkedPeers {
        dialed, answered, ..
    } = link_two_peers(dialing_secret, answering_secret).await?;
    let (closing, _other_closing) =
        tokio::join!(answered.sender.close(), dialed.sender.close());
    closing
}

async fn close_lost_link(
    dialing_secret: &EndpointSecret,
    answering_secret: &EndpointSecret,
) -> Result<Result<(), PeerError>, PeerError> {
    let peers = link_two_peers(dialing_secret, answering_secret).await?;
    peers.dialing.close().await;
    Ok(peers.dialed.sender.close().await)
}

async fn close_forgotten_link(
    laptop_secret: &EndpointSecret,
    home_secret: &EndpointSecret,
) -> Result<(), PeerError> {
    let (laptop, laptop_address) = open_peer(laptop_secret)?;
    let surroundings = Surroundings {
        networks: Vec::new(),
        reach: NetworkReach::AnyNetwork,
    };
    let home_door = FrontDoor::open(OWN_IP, &[], surroundings)?;
    let home = PeerEndpoint::open(&home_door, home_secret)?;
    let home_address = EndpointKeys::from_secret(home_secret)
        .address_at(vec![home_door.place()]);
    laptop.know_only(from_ref(&home_address))?;
    home.know_only(&[laptop_address])?;
    let (to_home, to_laptop) =
        tokio::try_join!(laptop.connect(&home_address), home.accept())?;

    home_door.set_reach(NetworkReach::SameNetworkOnly);
    drop(to_laptop);
    sleep(FORGETTING_TIME).await;
    home_door.set_reach(NetworkReach::AnyNetwork);
    to_home.sender.close().await
}

fn visit_and_quit(
    laptop_secret: &EndpointSecret,
    home: &PeerAddress,
) -> Result<(), PeerError> {
    let laptop_runtime = build_runtime().map_err(PeerError::Socket)?;
    laptop_runtime.block_on(async {
        let (laptop, _) = open_peer(laptop_secret)?;
        laptop.know_only(from_ref(home))?;
        let mut link = laptop.connect(home).await?;
        link.receiver.receive_frame().await?;
        laptop.close().await;
        Ok(())
    })
}

async fn is_goodbye_heard(
    laptop_secret: EndpointSecret,
    home_secret: &EndpointSecret,
) -> Result<bool, PeerError> {
    let (home, home_address) = open_peer(home_secret)?;
    let laptop_keys = EndpointKeys::from_secret(&laptop_secret);
    home.know_only(&[laptop_keys.address_at(Vec::new())])?;
    let visit =
        spawn_blocking(move || visit_and_quit(&laptop_secret, &home_address));

    let mut link = timeout(PATIENCE, home.accept())
        .await
        .map_err(|_| PeerError::Unreachable)??;
    link.sender.send_frame(WELCOME).await?;
    let goodbye = timeout(PATIENCE, link.receiver.receive_frame()).await;
    visit.await.map_err(|_| PeerError::EndpointClosed)??;
    Ok(goodbye.is_ok())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CLOSING_CASES))]

    #[test]
    fn test_close_property_an_answered_link_is_acknowledged(
        dialing_secret in any_secret(),
        answering_secret in any_secret(),
    ) {
        let closing = build_runtime()?
            .block_on(close_answered_link(&dialing_secret, &answering_secret));

        prop_assert!(closing.is_ok(), "{closing:?}");
    }

    #[test]
    fn test_close_property_the_other_device_hears_it_before_the_app_quits(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
    ) {
        let is_heard = build_runtime()?
            .block_on(is_goodbye_heard(laptop_secret, &home_secret))?;

        prop_assert!(is_heard);
    }

    #[test]
    fn test_close_property_words_that_already_arrived_are_still_read(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        sent_words in prop::collection::vec(any::<[u8; 16]>(), 1..6),
    ) {
        let heard_words = build_runtime()?.block_on(async {
            let peers = link_two_peers(&laptop_secret, &home_secret).await?;
            let mut to_laptop = peers.answered.sender;
            let mut from_home = peers.dialed.receiver;
            for words in &sent_words {
                to_laptop.send_frame(words).await?;
            }
            sleep(ARRIVAL_TIME).await;
            peers.dialed.sender.close().await?;

            let mut heard_words = Vec::new();
            for _ in &sent_words {
                heard_words.push(from_home.receive_frame().await?);
            }
            Ok::<_, PeerError>(heard_words)
        })?;

        let expected_words: Vec<Option<Vec<u8>>> =
            sent_words.iter().map(|words| Some(words.to_vec())).collect();
        prop_assert_eq!(heard_words, expected_words);
    }

    #[test]
    fn test_close_property_a_closed_endpoint_passes_no_more_words(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        words in any::<[u8; 16]>(),
        frame_count in 1_usize..6,
    ) {
        let heard = build_runtime()?.block_on(async {
            let peers = link_two_peers(&laptop_secret, &home_secret).await?;
            let mut to_laptop = peers.answered.sender;
            let mut from_home = peers.dialed.receiver;
            for _ in 0..frame_count {
                to_laptop.send_frame(&words).await?;
            }
            sleep(ARRIVAL_TIME).await;
            peers.dialing.close().await;
            Ok::<_, PeerError>(from_home.receive_frame().await)
        })?;

        prop_assert!(heard.is_err(), "{heard:?}");
    }

    #[test]
    fn test_close_property_a_lost_goodbye_of_the_other_side_is_no_error(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
    ) {
        let closing = build_runtime()?
            .block_on(close_forgotten_link(&laptop_secret, &home_secret));

        prop_assert!(closing.is_ok(), "{closing:?}");
    }

    #[test]
    fn test_close_property_a_lost_link_is_reported(
        dialing_secret in any_secret(),
        answering_secret in any_secret(),
    ) {
        let closing = build_runtime()?
            .block_on(close_lost_link(&dialing_secret, &answering_secret))?;

        let is_reported =
            matches!(closing, Err(PeerError::CloseNotAcknowledged(_)));
        prop_assert!(is_reported, "{closing:?}");
    }
}
