use std::net::IpAddr;
use std::time::Duration;

use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_connection::{PeerConnection, PeerStream};
use orchestration_p2p::peer_error::PeerError;
use proptest::prelude::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::time::sleep;

use crate::any_secret::any_secret;
use crate::town::{any_own_ip, build_runtime};
use crate::visit::Visit;

const GOODBYE_CASES: u32 = 6;
const ARRIVAL_TIME: Duration = Duration::from_millis(200);

type Word = [u8; 16];

fn any_told_words()
-> impl Strategy<Value = ([EndpointSecret; 2], IpAddr, Vec<Word>)> {
    let secrets = [any_secret(), any_secret()];
    let words = prop::collection::vec(any::<Word>(), 1..8);
    (secrets, any_own_ip(), words).prop_filter(
        "two devices never have the same secret",
        |([laptop_secret, home_secret], _, _)| laptop_secret != home_secret,
    )
}

async fn visit_and_tell(
    secrets: &[EndpointSecret; 2],
    ip: IpAddr,
    words: &[Word],
) -> Result<(Visit, PeerConnection), PeerError> {
    let visit = Visit::begin(secrets, ip).await?;
    let guest = visit.take_guest().await?;
    for word in words {
        let mut stream = visit.link.open_stream().await?;
        stream.write_all(word).await.map_err(PeerError::Stream)?;
        stream.shutdown().await.map_err(PeerError::Stream)?;
    }
    Ok((visit, guest))
}

async fn collect_streams(guest: PeerConnection) -> Vec<PeerStream> {
    let mut streams = Vec::new();
    while let Ok(stream) = guest.accept_stream().await {
        streams.push(stream);
    }
    streams
}

async fn count_readable(streams: Vec<PeerStream>, words: &[Word]) -> usize {
    let mut readable_count = 0;
    for (mut stream, word) in streams.into_iter().zip(words) {
        let mut heard = Vec::new();
        let is_read = stream.read_to_end(&mut heard).await.is_ok();
        readable_count += usize::from(is_read && heard == word);
    }
    readable_count
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GOODBYE_CASES))]

    #[test]
    fn test_accept_stream_property_words_before_a_goodbye_are_read(
        (secrets, ip, words) in any_told_words(),
        is_removed_then in any::<bool>(),
    ) {
        let readable_count = build_runtime()?.block_on(async {
            let (visit, guest) = visit_and_tell(&secrets, ip, &words).await?;
            sleep(ARRIVAL_TIME).await;
            drop(visit.link);

            let streams = collect_streams(guest).await;
            if is_removed_then {
                visit.home.endpoint.know_only(&[])?;
            }
            Ok::<_, PeerError>(count_readable(streams, &words).await)
        })?;

        let expected_count = if is_removed_then { 0 } else { words.len() };
        prop_assert_eq!(readable_count, expected_count);
    }

    #[test]
    fn test_cut_off_property_a_stream_of_a_removed_device_falls_silent(
        (secrets, ip, words) in any_told_words(),
        keeps_the_connection in any::<bool>(),
    ) {
        let readable_count = build_runtime()?.block_on(async {
            let (visit, guest) = visit_and_tell(&secrets, ip, &words).await?;
            let mut streams = Vec::new();
            for _ in &words {
                streams.push(guest.accept_stream().await?);
            }
            sleep(ARRIVAL_TIME).await;
            let _kept = keeps_the_connection.then_some(guest);
            visit.remove_laptop()?;
            Ok::<_, PeerError>(count_readable(streams, &words).await)
        })?;

        prop_assert_eq!(readable_count, 0);
    }
}
