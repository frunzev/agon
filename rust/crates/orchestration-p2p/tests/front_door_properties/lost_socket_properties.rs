use std::future::poll_fn;
use std::io::{self, ErrorKind, IoSliceMut};
use std::net::{IpAddr, SocketAddr, UdpSocket};
use std::sync::Arc;
use std::time::Duration;

use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::lasting_socket::LastingSocket;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::system_socket::SystemSocket;
use proptest::prelude::*;
use quinn::AsyncUdpSocket;
use quinn::udp::{RecvMeta, Transmit};
use tokio::time::{pause, sleep, timeout};

use crate::any_secret::any_secret;
use crate::mortal_binder::{
    DEAD_AT_ONCE, Fate, LIVES_ON, MortalBinder, open_mortal_machine,
};
use crate::own_machine::inside_own_machine;
use crate::socket_trouble_properties::any_failure;
use crate::town::{
    ANY_PORT, Machine, any_own_ip, build_runtime, hear_echo, pair,
};

const LOSS_CASES: u32 = 6;
const SECOND: Duration = Duration::from_secs(1);
const MOST_BINDS_PER_SECOND: u32 = 10;
const BINDS_AT_THE_START: u32 = 2;
const LONGEST_LETTER: usize = 2048;
const MESSAGE: &[u8] = b"after the sleep";
const QUIET_TIME: Duration = Duration::from_millis(50);

fn any_fate() -> impl Strategy<Value = Fate> {
    prop_oneof![
        Just(Fate::Refused),
        (0_u32..20).prop_map(Fate::HearsLetters),
    ]
}

async fn hear_once(socket: &dyn AsyncUdpSocket) -> io::Result<usize> {
    let mut letter = [0; LONGEST_LETTER];
    poll_fn(|context| {
        let mut buffers = [IoSliceMut::new(&mut letter)];
        let mut metas = [RecvMeta::default()];
        socket.poll_recv(context, &mut buffers, &mut metas)
    })
    .await
}

async fn talk_both_ways(
    secrets: &[EndpointSecret; 2],
    ip: IpAddr,
    binder: MortalBinder,
) -> Result<[Vec<u8>; 2], PeerError> {
    let place = SocketAddr::new(ip, ANY_PORT);
    let surroundings = inside_own_machine();
    let sleeper =
        open_mortal_machine(&secrets[0], place, binder, surroundings, None)?;
    let friend = Machine::open(&secrets[1], ip)?;
    pair(&sleeper, &friend)?;
    sleeper.start_echoing();
    friend.start_echoing();

    let link = sleeper.dial(&friend.address).await?;
    let echo = hear_echo(&link, MESSAGE).await?;
    let link_back = friend.dial(&sleeper.address).await?;
    let echo_back = hear_echo(&link_back, MESSAGE).await?;
    let later_echo = hear_echo(&link, &echo).await?;
    Ok([later_echo, echo_back])
}

async fn count_binds(
    binder: Arc<MortalBinder>,
    ip: IpAddr,
    peaceful_time: Duration,
    time_without_socket: Duration,
) -> io::Result<u32> {
    pause();
    let place = SocketAddr::new(ip, ANY_PORT);
    let shared_binder = Arc::<MortalBinder>::clone(&binder);
    let socket = LastingSocket::open(shared_binder, place)?;
    sleep(peaceful_time).await;
    let _still_deaf = timeout(time_without_socket, hear_once(&socket)).await;
    Ok(binder.bind_count())
}

async fn send_without_socket(
    binder: MortalBinder,
    ip: IpAddr,
    words: &[u8],
) -> io::Result<bool> {
    pause();
    let place = SocketAddr::new(ip, ANY_PORT);
    let socket = Arc::new(LastingSocket::open(Arc::new(binder), place)?);
    let hearing = timeout(SECOND, hear_once(&*socket)).await;

    let mut poller = Arc::clone(&socket).create_io_poller();
    let writable = poll_fn(|context| poller.as_mut().poll_writable(context));
    timeout(SECOND, writable).await??;
    socket.try_send(&Transmit {
        destination: socket.local_addr()?,
        ecn: None,
        contents: words,
        segment_size: None,
        src_ip: None,
    })?;
    Ok(hearing.is_err())
}

async fn hear_a_refusal(
    ip: IpAddr,
    words: &[u8],
) -> io::Result<io::Result<usize>> {
    let left_place = UdpSocket::bind((ip, ANY_PORT))?.local_addr()?;
    let caller = UdpSocket::bind((ip, ANY_PORT))?;
    caller.connect(left_place)?;
    caller.send(words)?;
    let socket = SystemSocket::new(caller)?;
    Ok(timeout(SECOND, hear_once(&socket)).await?)
}

async fn hear_letters_then_nothing(
    ip: IpAddr,
    letters: &[Vec<u8>],
) -> io::Result<(Vec<usize>, bool)> {
    let writer = UdpSocket::bind((ip, ANY_PORT))?;
    let socket = SystemSocket::new(UdpSocket::bind((ip, ANY_PORT))?)?;
    let mut heard_counts = Vec::new();
    for letter in letters {
        writer.send_to(letter, socket.local_addr()?)?;
        heard_counts.push(hear_once(&socket).await?);
    }
    let silence = timeout(QUIET_TIME, hear_once(&socket)).await;
    Ok((heard_counts, silence.is_err()))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(LOSS_CASES))]

    #[test]
    fn test_poll_recv_property_a_quiet_socket_waits_for_the_next_letter(
        ip in any_own_ip().prop_map(|ip| ip.to_canonical()),
        letters in prop::collection::vec(
            prop::collection::vec(any::<u8>(), 1..200),
            0..8,
        ),
    ) {
        let hearing = hear_letters_then_nothing(ip, &letters);

        let (heard_counts, is_waiting) =
            build_runtime()?.block_on(hearing)?;

        prop_assert_eq!(heard_counts, vec![1; letters.len()]);
        prop_assert!(is_waiting);
    }

    #[test]
    fn test_poll_recv_property_links_outlive_every_lost_socket(
        secrets in [any_secret(), any_secret()],
        ip in any_own_ip(),
        first_letter_count in 0_u32..20,
        later_fates in prop::collection::vec(any_fate(), 1..3),
        failure in any_failure(),
    ) {
        let mut fates = vec![Fate::HearsLetters(first_letter_count)];
        fates.extend(later_fates);
        let binder = MortalBinder::new(fates, LIVES_ON, failure);

        let echoes = build_runtime()?
            .block_on(talk_both_ways(&secrets, ip, binder))?;

        prop_assert_eq!(echoes, [MESSAGE, MESSAGE]);
    }

    #[test]
    fn test_poll_recv_property_a_socket_lost_for_good_is_calmly_tried_again(
        ip in any_own_ip(),
        last_fate in prop_oneof![Just(Fate::Refused), Just(DEAD_AT_ONCE)],
        failure in any_failure(),
        peaceful_seconds in 0_u32..100,
        seconds in 1_u32..20,
    ) {
        let binder = MortalBinder::new(vec![DEAD_AT_ONCE], last_fate, failure);
        let counting = count_binds(
            Arc::new(binder),
            ip,
            SECOND * peaceful_seconds,
            SECOND * seconds,
        );

        let bind_count = build_runtime()?.block_on(counting)?;

        let most_binds =
            BINDS_AT_THE_START + MOST_BINDS_PER_SECOND * seconds;
        prop_assert!(bind_count >= seconds, "{bind_count}");
        prop_assert!(bind_count <= most_binds, "{bind_count}");
    }

    #[test]
    fn test_try_send_property_a_lost_socket_never_stops_a_sender(
        ip in any_own_ip(),
        words in prop::collection::vec(any::<u8>(), 1..200),
        failure in any_failure(),
    ) {
        let binder =
            MortalBinder::new(vec![DEAD_AT_ONCE], Fate::Refused, failure);

        let is_without_socket = build_runtime()?
            .block_on(send_without_socket(binder, ip, &words))?;

        prop_assert!(is_without_socket);
    }

    #[test]
    fn test_poll_recv_property_a_failing_socket_says_so(
        ip in any_own_ip().prop_map(|ip| ip.to_canonical()),
        words in prop::collection::vec(any::<u8>(), 1..200),
    ) {
        let heard = build_runtime()?.block_on(hear_a_refusal(ip, &words))?;

        let problem_kind = heard.map_err(|problem| problem.kind());
        prop_assert_eq!(problem_kind, Err(ErrorKind::ConnectionRefused));
    }
}
