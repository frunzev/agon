use std::time::Duration;

use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::frame_codec::{FrameError, encode_frame_length};
use orchestration_p2p::peer_error::PeerError;
use proptest::prelude::*;
use tokio::time::{pause, resume, sleep, timeout};

use crate::any_secret::any_secret;
use crate::peer_link_properties::link_pair::{build_runtime, link_two_peers};
use crate::peer_link_properties::plain_visit::Visit;

const LIMIT_CASES: u32 = 4;
const PATIENCE: Duration = Duration::from_secs(3);
const QUIET_TIME: Duration = Duration::from_millis(300);
const WELCOME_TIME: Duration = Duration::from_secs(11);
const UNFINISHED_CALL_LIMIT: usize = 16;
const LARGEST_REQUEST: usize = 1024 * 1024;

#[derive(Clone, Copy, Debug)]
enum Goodbye {
    Nobody,
    RemovedDevice,
    ThisDevice,
}

fn any_goodbye() -> impl Strategy<Value = Goodbye> {
    prop_oneof![
        Just(Goodbye::Nobody),
        Just(Goodbye::RemovedDevice),
        Just(Goodbye::ThisDevice),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(LIMIT_CASES))]

    #[test]
    fn test_send_frame_property_a_caller_asks_only_for_little(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        distance in 1..LARGEST_REQUEST,
    ) {
        let (short, long, after) = build_runtime()?.block_on(async {
            let peers = link_two_peers(&laptop_secret, &home_secret).await?;
            let mut to_home = peers.dialed.sender;
            let mut from_laptop = peers.answered.receiver;
            let _reading = tokio::spawn(async move {
                while let Ok(Some(_)) = from_laptop.receive_frame().await {}
            });
            let short_request = vec![1; LARGEST_REQUEST - distance];
            let long_request = vec![1; LARGEST_REQUEST + distance];
            let short = to_home.send_frame(&short_request).await;
            let long = to_home.send_frame(&long_request).await;
            let after = to_home.send_frame(&short_request).await;
            Ok::<_, PeerError>((short, long, after))
        })?;

        prop_assert!(short.is_ok(), "{short:?}");
        prop_assert!(long.is_err());
        prop_assert!(after.is_ok(), "{after:?}");
    }

    #[test]
    fn test_receive_frame_property_a_callers_long_request_is_refused(
        caller_secret in any_secret(),
        home_secret in any_secret(),
        excess_length in 1..LARGEST_REQUEST,
    ) {
        let heard = build_runtime()?.block_on(async {
            let visit = Visit::prepare(&caller_secret, &home_secret)?;
            let prefix = encode_frame_length(LARGEST_REQUEST + excess_length)?;
            let _speaking = visit.call_and_speak(&prefix).await?;
            let mut link = visit.home.accept().await?;
            let hearing = timeout(PATIENCE, link.receiver.receive_frame());
            hearing.await.map_err(|_| PeerError::Unreachable)
        })?;

        let is_refused = matches!(
            heard,
            Err(PeerError::Frame(FrameError::FrameTooLarge { .. })),
        );
        prop_assert!(is_refused, "{heard:?}");
    }

    #[test]
    fn test_accept_property_a_peer_link_has_a_single_stream(
        caller_secret in any_secret(),
        home_secret in any_secret(),
    ) {
        let has_second_stream = build_runtime()?.block_on(async {
            let visit = Visit::prepare(&caller_secret, &home_secret)?;
            let (connection, _stream) = visit.call_and_speak(&[]).await?;
            let _link = visit.home.accept().await?;
            let second = timeout(QUIET_TIME, connection.open_stream()).await;
            Ok::<_, PeerError>(second.is_ok())
        })?;

        prop_assert!(!has_second_stream);
    }

    #[test]
    fn test_accept_property_silent_calls_give_their_places_back(
        caller_secret in any_secret(),
        home_secret in any_secret(),
    ) {
        let later_visit = build_runtime()?.block_on(async {
            let visit = Visit::prepare(&caller_secret, &home_secret)?;
            let mut silent_calls = Vec::new();
            for _ in 0..UNFINISHED_CALL_LIMIT {
                silent_calls.push(visit.call_silently().await?);
            }
            pause();
            sleep(WELCOME_TIME).await;
            resume();
            let _speaking = visit.call_and_speak(&[]).await?;
            timeout(PATIENCE, visit.home.accept())
                .await
                .map_err(|_| PeerError::Unreachable)?
        });

        prop_assert!(later_visit.is_ok(), "{later_visit:?}");
    }

    #[test]
    fn test_receive_frame_property_a_removed_device_is_not_read_any_more(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        words in any::<[u8; 16]>(),
        frame_count in 1_usize..5,
        first_goodbye in any_goodbye(),
        returns_later in any::<bool>(),
    ) {
        let laptop_address =
            EndpointKeys::from_secret(&laptop_secret).address_at(Vec::new());

        let heard = build_runtime()?.block_on(async {
            let peers = link_two_peers(&laptop_secret, &home_secret).await?;
            let mut to_home = peers.dialed.sender;
            let mut from_laptop = peers.answered.receiver;
            for _ in 0..frame_count {
                to_home.send_frame(&words).await?;
            }
            sleep(QUIET_TIME).await;
            match first_goodbye {
                Goodbye::Nobody => {}
                Goodbye::RemovedDevice => to_home.close().await?,
                Goodbye::ThisDevice => peers.answered.sender.close().await?,
            }
            sleep(QUIET_TIME).await;
            peers.answering.know_only(&[])?;
            if returns_later {
                peers.answering.know_only(&[laptop_address])?;
            }
            let hearing = timeout(PATIENCE, from_laptop.receive_frame());
            hearing.await.map_err(|_| PeerError::Unreachable)?
        });

        prop_assert!(heard.is_err(), "{heard:?}");
    }
}
