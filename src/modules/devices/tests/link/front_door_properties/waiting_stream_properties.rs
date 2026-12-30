use std::time::Duration;

use agon_modules::devices::{PeerConnection, PeerError, PeerStream};
use proptest::prelude::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::time::timeout;

use crate::link::any_secret::any_secret;
use crate::link::front_door_properties::town::{any_own_ip, build_runtime};
use crate::link::front_door_properties::visit::Visit;

const WAITING_CASES: u32 = 6;
const MEGABYTE: usize = 1024 * 1024;
const FILLING_TIME: Duration = Duration::from_millis(200);
const PATIENCE: Duration = Duration::from_secs(3);

async fn fill_until_stuck(
    link: &PeerConnection,
    length: usize,
) -> Result<PeerStream, PeerError> {
    let mut stream = link.open_stream().await?;
    let words = vec![7; length];
    let _is_stuck = timeout(FILLING_TIME, stream.write_all(&words)).await;
    Ok(stream)
}

async fn say_and_hear(
    link: &PeerConnection,
    guest: &PeerConnection,
    words: &[u8],
) -> Result<Vec<u8>, PeerError> {
    let mut speaking = link.open_stream().await?;
    speaking.write_all(words).await.map_err(PeerError::Stream)?;
    speaking.shutdown().await.map_err(PeerError::Stream)?;
    let mut listening = guest.accept_stream().await?;
    let mut heard = Vec::new();
    listening
        .read_to_end(&mut heard)
        .await
        .map_err(PeerError::Stream)?;
    Ok(heard)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(WAITING_CASES))]

    #[test]
    fn test_open_stream_property_unread_streams_hold_up_no_other(
        secrets in [any_secret(), any_secret()],
        ip in any_own_ip(),
        unread_lengths in prop::collection::vec(1..2 * MEGABYTE, 1..=3),
        words in prop::collection::vec(any::<u8>(), 1..50_000),
    ) {
        prop_assume!(secrets[0] != secrets[1]);
        let heard = build_runtime()?.block_on(async {
            let visit = Visit::begin(&secrets, ip).await?;
            let guest = visit.take_guest().await?;
            let talking = async {
                let mut unread = Vec::new();
                for length in unread_lengths {
                    let speaking =
                        fill_until_stuck(&visit.link, length).await?;
                    unread.push((speaking, guest.accept_stream().await?));
                }
                say_and_hear(&visit.link, &guest, &words).await
            };
            timeout(PATIENCE, talking)
                .await
                .map_err(|_| PeerError::Unreachable)?
        });

        prop_assert!(matches!(&heard, Ok(heard) if *heard == words));
    }
}
