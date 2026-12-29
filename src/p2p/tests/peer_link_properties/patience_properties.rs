use std::thread;
use std::time::Duration;

use orchestration_core::device::RunnerLink;
use orchestration_p2p::peer_error::PeerError;
use proptest::prelude::*;
use tokio::task::yield_now;
use tokio::time::{Instant, advance, pause, timeout};

use crate::any_secret::any_secret;
use crate::peer_link_properties::link_pair::{build_runtime, link_two_peers};

const PATIENCE_CASES: u32 = 3;
const MEGABYTE: usize = 1024 * 1024;
const PATIENCE: Duration = Duration::from_secs(90);
const CLOSING_LIMIT: Duration = Duration::from_secs(11);
const SHORT_STEP: Duration = Duration::from_secs(1);
const DELIVERY_ROUNDS: usize = 8;
const DELIVERY_TIME: Duration = Duration::from_millis(1);

async fn let_a_second_pass() {
    advance(SHORT_STEP).await;
    for _ in 0..DELIVERY_ROUNDS {
        thread::sleep(DELIVERY_TIME);
        yield_now().await;
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PATIENCE_CASES))]

    #[test]
    fn test_send_frame_property_a_device_that_never_reads_is_let_go(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        frame_length in 3 * MEGABYTE..5 * MEGABYTE,
    ) {
        let (is_sent, link_kind) = build_runtime()?.block_on(async {
            let peers = link_two_peers(&laptop_secret, &home_secret).await?;
            let mut to_laptop = peers.answered.sender;
            let _never_read = peers.dialed;
            let sending = tokio::spawn(async move {
                let sent = to_laptop.send_frame(&vec![7; frame_length]).await;
                (sent.is_ok(), to_laptop.link_kind())
            });

            pause();
            let started_at = Instant::now();
            while !sending.is_finished() && started_at.elapsed() < PATIENCE {
                let_a_second_pass().await;
            }
            if !sending.is_finished() {
                return Err(PeerError::Unreachable);
            }
            sending.await.map_err(|_| PeerError::EndpointClosed)
        })?;

        prop_assert!(!is_sent);
        prop_assert_eq!(link_kind, RunnerLink::Unreachable);
    }

    #[test]
    fn test_send_frame_property_nothing_follows_a_broken_off_frame(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        long_length in 3 * MEGABYTE..5 * MEGABYTE,
        breaks_off_after in 1_u64..200,
        words in any::<[u8; 16]>(),
    ) {
        let is_followed = build_runtime()?.block_on(async {
            let peers = link_two_peers(&laptop_secret, &home_secret).await?;
            let mut to_laptop = peers.answered.sender;
            let mut from_home = peers.dialed.receiver;
            let long_frame = vec![7; long_length];
            let sending = to_laptop.send_frame(&long_frame);
            let limit = Duration::from_millis(breaks_off_after);
            let is_broken_off = timeout(limit, sending).await.is_err();
            if !is_broken_off {
                return Err(PeerError::Unreachable);
            }
            tokio::spawn(async move {
                while let Ok(Some(_)) = from_home.receive_frame().await {}
            });
            Ok(to_laptop.send_frame(&words).await.is_ok())
        })?;

        prop_assert!(!is_followed);
    }

    #[test]
    fn test_close_property_a_vanished_device_keeps_nobody_waiting(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        words in any::<[u8; 16]>(),
    ) {
        let (closing, waited) = build_runtime()?.block_on(async {
            let peers = link_two_peers(&laptop_secret, &home_secret).await?;
            let mut to_home = peers.dialed.sender;
            peers.answering.know_only(&[])?;
            to_home.send_frame(&words).await?;
            pause();
            let started_at = Instant::now();
            let closing = timeout(PATIENCE, to_home.close()).await;
            Ok::<_, PeerError>((closing, started_at.elapsed()))
        })?;

        prop_assert!(matches!(closing, Ok(Err(_))), "{:?}", closing);
        prop_assert!(waited <= CLOSING_LIMIT, "{:?}", waited);
    }
}
