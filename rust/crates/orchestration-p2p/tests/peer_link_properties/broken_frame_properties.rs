use std::time::Duration;

use orchestration_core::device::RunnerLink;
use orchestration_p2p::frame_codec::encode_frame_length;
use orchestration_p2p::peer_error::PeerError;
use proptest::prelude::*;
use proptest::sample::Index;
use tokio::io::AsyncWriteExt;
use tokio::time::timeout;

use crate::any_secret::any_secret;
use crate::peer_link_properties::link_pair::{build_runtime, link_two_peers};
use crate::peer_link_properties::plain_visit::Visit;

const BROKEN_FRAME_CASES: u32 = 8;
const PATIENCE: Duration = Duration::from_secs(3);
const SHORT_WAIT: Duration = Duration::from_millis(100);
const LARGEST_REQUEST: usize = 1024 * 1024;

fn any_words() -> impl Strategy<Value = Vec<u8>> {
    prop::collection::vec(any::<u8>(), 1..200)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(BROKEN_FRAME_CASES))]

    #[test]
    fn test_receive_frame_property_the_rest_of_a_frame_is_never_a_word(
        caller_secret in any_secret(),
        home_secret in any_secret(),
        beginning in any_words(),
        hidden_words in any_words(),
        break_position in any::<Index>(),
    ) {
        let hidden_prefix = encode_frame_length(hidden_words.len())?;
        let hidden_frame = [&hidden_prefix[..], &hidden_words].concat();
        let whole_length = beginning.len() + hidden_frame.len();
        let prefix = encode_frame_length(whole_length)?;
        let early_part = [&prefix[..], &beginning].concat();
        let break_position = break_position.index(early_part.len()) + 1;
        let (heard_part, late_part) = early_part.split_at(break_position);
        let rest = [late_part, &hidden_frame].concat();

        let (is_broken_off, heard) = build_runtime()?.block_on(async {
            let visit = Visit::prepare(&caller_secret, &home_secret)?;
            let (_connection, mut stream) =
                visit.call_and_speak(heard_part).await?;
            let mut link = visit.home.accept().await?;
            let hearing = timeout(SHORT_WAIT, link.receiver.receive_frame());
            let is_broken_off = hearing.await.is_err();
            stream.write_all(&rest).await.map_err(PeerError::Stream)?;
            let hearing = timeout(PATIENCE, link.receiver.receive_frame());
            Ok::<_, PeerError>((is_broken_off, hearing.await))
        })?;

        prop_assert!(is_broken_off);
        prop_assert!(matches!(heard, Ok(Err(_))), "{heard:?}");
    }

    #[test]
    fn test_receive_frame_property_waiting_in_vain_breaks_nothing(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        words in any_words(),
        vain_waits in 1..4,
    ) {
        let heard = build_runtime()?.block_on(async {
            let peers = link_two_peers(&laptop_secret, &home_secret).await?;
            let mut to_home = peers.dialed.sender;
            let mut from_laptop = peers.answered.receiver;
            for _ in 0..vain_waits {
                let hearing = timeout(SHORT_WAIT, from_laptop.receive_frame());
                if hearing.await.is_ok() {
                    return Err(PeerError::Unreachable);
                }
            }
            to_home.send_frame(&words).await?;
            from_laptop.receive_frame().await
        })?;

        prop_assert_eq!(heard, Some(words));
    }

    #[test]
    fn test_receive_frame_property_a_refused_frame_ends_the_link(
        caller_secret in any_secret(),
        home_secret in any_secret(),
        excess_length in 1..LARGEST_REQUEST,
        later_words in any_words(),
    ) {
        let long_prefix =
            encode_frame_length(LARGEST_REQUEST + excess_length)?;
        let later_prefix = encode_frame_length(later_words.len())?;
        let spoken = [&long_prefix[..], &later_prefix, &later_words].concat();

        let (refused, heard_later, link_kind) =
            build_runtime()?.block_on(async {
                let visit = Visit::prepare(&caller_secret, &home_secret)?;
                let _speaking = visit.call_and_speak(&spoken).await?;
                let mut link = visit.home.accept().await?;
                let refused = link.receiver.receive_frame().await;
                let link_kind = link.sender.link_kind();
                let heard_later = link.receiver.receive_frame().await;
                Ok::<_, PeerError>((refused, heard_later, link_kind))
            })?;

        prop_assert!(refused.is_err());
        prop_assert!(heard_later.is_err(), "{heard_later:?}");
        prop_assert_eq!(link_kind, RunnerLink::Unreachable);
    }
}
