use std::net::IpAddr;
use std::slice::from_ref;
use std::sync::Arc;
use std::time::Duration;

use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_connection::PeerConnection;
use orchestration_p2p::peer_error::PeerError;
use proptest::prelude::*;
use tokio::io::AsyncWriteExt;
use tokio::task::JoinSet;
use tokio::time::{sleep, timeout};

use crate::any_secret::any_secret;
use crate::town::{
    Machine, TOWN_PROTOCOL, any_own_ip, build_runtime, hear_echo, open_pair,
};
use crate::visit::Visit;

const GREEDY_CASES: u32 = 4;
const DIALING_TIME: Duration = Duration::from_secs(1);
const QUIET_TIME: Duration = Duration::from_millis(300);
const HANGING_UP_TIME: Duration = Duration::from_millis(10);
const OPEN_LINK_LIMIT: usize = 32;
const WAITING_CALL_LIMIT: usize = 16;
const UNREAD_LIMIT: usize = 1024 * 1024;
const PIECE: &[u8] = &[7; 64 * 1024];
const MESSAGE: &[u8] = b"may i come in";

struct Neighbors {
    home: Machine,
    greedy: Machine,
    honest: Machine,
}

fn settle_neighbors(
    secrets: [EndpointSecret; 3],
    ip: IpAddr,
) -> Result<Neighbors, PeerError> {
    let [home_secret, greedy_secret, honest_secret] = secrets;
    let home = Machine::open(&home_secret, ip)?;
    let greedy = Machine::open(&greedy_secret, ip)?;
    let honest = Machine::open(&honest_secret, ip)?;
    greedy.endpoint.know_only(from_ref(&home.address))?;
    honest.endpoint.know_only(from_ref(&home.address))?;
    home.endpoint
        .know_only(&[greedy.address.clone(), honest.address.clone()])?;
    Ok(Neighbors {
        home,
        greedy,
        honest,
    })
}

async fn is_honest_taken_in(
    neighbors: &Neighbors,
    idle_count: usize,
) -> Result<bool, PeerError> {
    let Neighbors {
        home,
        greedy,
        honest,
    } = neighbors;
    let mut idle_calls = JoinSet::new();
    for _ in 0..idle_count {
        let endpoint = Arc::clone(&greedy.endpoint);
        let home_address = home.address.clone();
        idle_calls.spawn(async move {
            endpoint.connect(&home_address, TOWN_PROTOCOL).await
        });
        sleep(Duration::from_millis(10)).await;
    }
    let honest_link = honest.dial(&home.address).await?;
    sleep(QUIET_TIME).await;

    let honest_key = honest.address.endpoint_public_key;
    while let Ok(guest) = timeout(QUIET_TIME, home.endpoint.accept()).await {
        if guest?.remote_public_key() == honest_key {
            return Ok(!honest_link.is_closed());
        }
    }
    Ok(false)
}

async fn dial_until_refused(
    caller: &Machine,
    home: &Machine,
    call_count: usize,
) -> Vec<PeerConnection> {
    let mut links = Vec::new();
    for _ in 0..call_count {
        let dialing = caller.dial(&home.address);
        match timeout(DIALING_TIME, dialing).await {
            Ok(Ok(link)) => links.push(link),
            _ => break,
        }
    }
    links
}

async fn hang_up_until_refused(
    caller: &Machine,
    home: &Machine,
    call_count: usize,
) -> usize {
    let mut answered_count = 0;
    for _ in 0..call_count {
        let dialing = caller.dial(&home.address);
        let Ok(Ok(link)) = timeout(DIALING_TIME, dialing).await else {
            break;
        };
        answered_count += 1;
        sleep(HANGING_UP_TIME).await;
        link.cut_off();
    }
    answered_count
}

async fn write_until_stopped(
    link: &PeerConnection,
    stream_count: usize,
) -> Result<usize, PeerError> {
    let mut written_count = 0;
    let mut streams = Vec::new();
    for _ in 0..stream_count {
        let mut stream = link.open_stream().await?;
        while let Ok(written) = timeout(QUIET_TIME, stream.write(PIECE)).await
        {
            written_count += written.map_err(PeerError::Stream)?;
        }
        streams.push(stream);
    }
    Ok(written_count)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GREEDY_CASES))]

    #[test]
    fn test_accept_property_idle_links_of_one_device_shut_nobody_out(
        secrets in [any_secret(), any_secret(), any_secret()],
        idle_count in 32_usize..48,
        ip in any_own_ip(),
    ) {
        let is_taken_in = build_runtime()?.block_on(async {
            let neighbors = settle_neighbors(secrets, ip)?;
            is_honest_taken_in(&neighbors, idle_count).await
        })?;

        prop_assert!(is_taken_in);
    }

    #[test]
    fn test_accept_property_one_device_holds_only_so_many_links(
        secrets in [any_secret(), any_secret(), any_secret()],
        call_count in 40_usize..60,
        ip in any_own_ip(),
    ) {
        let (held_count, honest_echo, later_echo) =
            build_runtime()?.block_on(async {
                let neighbors = settle_neighbors(secrets, ip)?;
                let Neighbors { home, greedy, honest } = &neighbors;
                home.start_echoing();
                let links = dial_until_refused(greedy, home, call_count).await;
                let held_count = links.len();
                let honest_link = honest.dial(&home.address).await?;
                let honest_echo = hear_echo(&honest_link, MESSAGE).await?;
                for link in links {
                    link.cut_off();
                }
                sleep(QUIET_TIME).await;
                let later_link = greedy.dial(&home.address).await?;
                let later_echo = hear_echo(&later_link, MESSAGE).await?;
                Ok::<_, PeerError>((held_count, honest_echo, later_echo))
            })?;

        prop_assert!(held_count > 0);
        prop_assert!(held_count <= OPEN_LINK_LIMIT);
        prop_assert_eq!(honest_echo, MESSAGE);
        prop_assert_eq!(later_echo, MESSAGE);
    }

    #[test]
    fn test_accept_property_hung_up_calls_never_pile_up(
        caller_secret in any_secret(),
        home_secret in any_secret(),
        call_count in 20_usize..40,
        ip in any_own_ip(),
    ) {
        let answered_count = build_runtime()?.block_on(async {
            let (caller, home) = open_pair(&caller_secret, &home_secret, ip)?;
            let calling = hang_up_until_refused(&caller, &home, call_count);
            Ok::<_, PeerError>(calling.await)
        })?;

        prop_assert!(answered_count > 0);
        prop_assert!(answered_count <= WAITING_CALL_LIMIT);
    }

    #[test]
    fn test_connect_property_unread_words_take_little_memory(
        secrets in [any_secret(), any_secret()],
        stream_count in 2_usize..5,
        ip in any_own_ip(),
    ) {
        let written_count = build_runtime()?.block_on(async {
            let visit = Visit::begin(&secrets, ip).await?;
            let _unread_link = visit.take_guest().await?;
            write_until_stopped(&visit.link, stream_count).await
        })?;

        prop_assert!(written_count <= UNREAD_LIMIT);
    }
}
