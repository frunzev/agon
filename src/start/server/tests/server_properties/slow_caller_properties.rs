use std::future::pending;
use std::io;
use std::net::Ipv4Addr;
use std::sync::Arc;
use std::time::Duration;

use agon_modules::devices::serve_app_server;
use proptest::prelude::*;
use proptest::sample::Index;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::{Instant, sleep, timeout};

use crate::stream_caller::{HEALTHY_ANSWER_START, ROAD_LENGTH, begin_serving};
use crate::support::server_properties::test_client::TestServer;
use crate::support::server_properties::upload_steps::build_paused_runtime;

const CALLER_CASES: u32 = 12;
const SOCKET_CASES: u32 = 4;
const GIVING_UP_TIME: Duration = Duration::from_secs(31);
const PATIENCE: Duration = Duration::from_secs(600);
const LONGEST_HEAD: usize = 64 * 1024;
const LONGEST_HEAD_READ: usize = 2 * LONGEST_HEAD;

fn write_head(filler_length: usize) -> Vec<u8> {
    let filler = "a".repeat(filler_length);
    format!("GET /health HTTP/1.1\r\nhost: a\r\nx-filler: {filler}\r\n\r\n")
        .into_bytes()
}

fn write_unfinished_head(
    (filler_length, cut_position): (usize, Index),
) -> Vec<u8> {
    let mut head = write_head(filler_length);
    head.truncate(cut_position.index(head.len()));
    head
}

fn any_unfinished_head() -> impl Strategy<Value = Vec<u8>> {
    (0..LONGEST_HEAD / 2, any::<Index>()).prop_map(write_unfinished_head)
}

async fn hear_until_the_end(
    mut caller: impl AsyncReadExt + Unpin,
) -> io::Result<(Vec<u8>, Duration)> {
    let started_at = Instant::now();
    let mut answer = Vec::new();
    timeout(PATIENCE, caller.read_to_end(&mut answer)).await??;
    Ok((answer, started_at.elapsed()))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CALLER_CASES))]

    #[test]
    fn test_serve_stream_property_a_head_that_never_ends_is_given_up(
        unfinished_head in any_unfinished_head(),
    ) {
        let test = TestServer::start();

        let (answer, waited) = build_paused_runtime()?.block_on(async {
            let mut caller = begin_serving(&test);
            caller.write_all(&unfinished_head).await?;
            hear_until_the_end(caller).await
        })?;

        prop_assert!(!answer.starts_with(HEALTHY_ANSWER_START));
        prop_assert!(waited <= GIVING_UP_TIME, "{:?}", waited);
    }

    #[test]
    fn test_serve_stream_property_a_slow_head_is_still_understood(
        filler_length in 0..LONGEST_HEAD / 2,
        piece_count in 1..20_usize,
    ) {
        let test = TestServer::start();
        let head = write_head(filler_length);

        let (answer, waited) = build_paused_runtime()?.block_on(async {
            let mut caller = begin_serving(&test);
            for piece in head.chunks(head.len().div_ceil(piece_count)) {
                caller.write_all(piece).await?;
                sleep(Duration::from_secs(1)).await;
            }
            hear_until_the_end(caller).await
        })?;

        prop_assert!(answer.starts_with(HEALTHY_ANSWER_START));
        prop_assert!(waited <= GIVING_UP_TIME, "{:?}", waited);
    }

    #[test]
    fn test_serve_stream_property_a_long_head_is_refused_at_once(
        excess_length in 0..ROAD_LENGTH / 2,
    ) {
        let test = TestServer::start();
        let head = write_head(LONGEST_HEAD_READ + excess_length);

        let (answer, waited) = build_paused_runtime()?.block_on(async {
            let mut caller = begin_serving(&test);
            caller.write_all(&head).await?;
            hear_until_the_end(caller).await
        })?;

        prop_assert!(!answer.starts_with(HEALTHY_ANSWER_START));
        prop_assert!(waited < Duration::from_secs(1), "{:?}", waited);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SOCKET_CASES))]

    #[test]
    fn test_serve_app_server_property_no_caller_stays_without_a_request(
        unfinished_head in any_unfinished_head(),
    ) {
        let test = TestServer::start();

        let (answer, waited) = build_paused_runtime()?.block_on(async {
            let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
            let place = listener.local_addr()?;
            let server = Arc::clone(&test.server);
            tokio::spawn(serve_app_server(listener, server, pending()));
            let mut caller = TcpStream::connect(place).await?;
            caller.write_all(&unfinished_head).await?;
            hear_until_the_end(caller).await
        })?;

        prop_assert!(!answer.starts_with(HEALTHY_ANSWER_START));
        prop_assert!(waited < PATIENCE, "{:?}", waited);
    }
}
