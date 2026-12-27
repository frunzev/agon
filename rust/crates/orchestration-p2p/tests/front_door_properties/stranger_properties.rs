use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::slice::from_ref;
use std::time::Duration;

use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_error::PeerError;
use proptest::prelude::*;
use tokio::task::spawn_blocking;
use tokio::time::{sleep, timeout};

use crate::any_secret::any_secret;
use crate::masked_caller::call_with_mask;
use crate::town::{Machine, any_own_ip, build_runtime, hear_echo, open_pair};

const STRANGER_CASES: u32 = 8;
const PATIENCE: Duration = Duration::from_secs(3);
const QUIET_TIME: Duration = Duration::from_millis(200);
const LONGEST_JUNK: usize = 1400;
const MESSAGE: &[u8] = b"are you there";

fn count_answers_to(
    junk: &[Vec<u8>],
    place: SocketAddr,
) -> std::io::Result<usize> {
    let stranger = UdpSocket::bind((place.ip(), 0))?;
    stranger.set_read_timeout(Some(QUIET_TIME))?;
    for datagram in junk {
        stranger.send_to(datagram, place)?;
    }
    let mut answer = [0; LONGEST_JUNK];
    let mut answer_count = 0;
    while stranger.recv_from(&mut answer).is_ok() {
        answer_count += 1;
    }
    Ok(answer_count)
}

fn any_junk() -> impl Strategy<Value = Vec<u8>> {
    prop_oneof![
        1 => Just(Vec::new()),
        9 => prop::collection::vec(any::<u8>(), 1..LONGEST_JUNK),
    ]
}

async fn is_welcomed_with_mask(
    caller_secret: &EndpointSecret,
    mask_secret: &EndpointSecret,
    home_secret: &EndpointSecret,
    paired_secrets: &[&EndpointSecret],
) -> Result<bool, PeerError> {
    let home = Machine::open(home_secret, Ipv4Addr::LOCALHOST.into())?;
    let mut paired = Vec::new();
    for paired_secret in paired_secrets {
        let paired_keys = EndpointKeys::from_secret(paired_secret);
        paired.push(paired_keys.address_at(Vec::new()));
    }
    home.endpoint.know_only(&paired)?;

    let connecting =
        call_with_mask(caller_secret, mask_secret, &home.address).await?;
    let connection = timeout(PATIENCE, connecting)
        .await
        .map_err(|_| PeerError::Unreachable)??;
    tokio::select! {
        guest = home.endpoint.accept() => Ok(guest.is_ok()),
        _ = connection.closed() => Ok(false),
        () = sleep(PATIENCE) => Err(PeerError::Unreachable),
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(STRANGER_CASES))]

    #[test]
    fn test_accept_property_a_stranger_finds_nobody_at_home(
        stranger_secret in any_secret(),
        home_secret in any_secret(),
        ip in any_own_ip(),
    ) {
        let dialed = build_runtime()?.block_on(async {
            let stranger = Machine::open(&stranger_secret, ip)?;
            let home = Machine::open(&home_secret, ip)?;
            stranger.endpoint.know_only(from_ref(&home.address))?;
            stranger.dial_in_vain(&home.address).await
        });

        prop_assert!(matches!(dialed, Err(PeerError::Unreachable)));
    }

    #[test]
    fn test_accept_property_a_paired_device_cannot_wear_a_mask(
        caller_secret in any_secret(),
        mask_secret in any_secret(),
        home_secret in any_secret(),
        is_mask_paired in any::<bool>(),
    ) {
        let caller_alone = [&caller_secret];
        let mut paired_secrets = vec![&caller_secret];
        if is_mask_paired {
            paired_secrets.push(&mask_secret);
        }

        let (barefaced, masked) = build_runtime()?.block_on(async {
            let barefaced = is_welcomed_with_mask(
                &caller_secret,
                &caller_secret,
                &home_secret,
                &caller_alone,
            );
            let barefaced = barefaced.await?;
            let masked = is_welcomed_with_mask(
                &caller_secret,
                &mask_secret,
                &home_secret,
                &paired_secrets,
            );
            Ok::<_, PeerError>((barefaced, masked.await?))
        })?;

        prop_assert!(barefaced);
        prop_assert!(!masked);
    }

    #[test]
    fn test_accept_property_junk_gets_no_answer_and_breaks_nothing(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        ip in any_own_ip(),
        junk in prop::collection::vec(any_junk(), 1..64),
    ) {
        let (answer_count, echo) = build_runtime()?.block_on(async {
            let (laptop, home) = open_pair(&laptop_secret, &home_secret, ip)?;
            home.start_echoing();
            let place = home.place();
            let answer_count =
                spawn_blocking(move || count_answers_to(&junk, place))
                    .await
                    .map_err(|_| PeerError::EndpointClosed)?
                    .map_err(PeerError::Stream)?;
            let connection = laptop.dial(&home.address).await?;
            let echo = hear_echo(&connection, MESSAGE).await?;
            Ok::<_, PeerError>((answer_count, echo))
        })?;

        prop_assert_eq!(answer_count, 0);
        prop_assert_eq!(echo, MESSAGE);
    }

    #[test]
    fn test_know_only_property_a_device_added_again_links_again(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        ip in any_own_ip(),
    ) {
        let echo = build_runtime()?.block_on(async {
            let (laptop, home) = open_pair(&laptop_secret, &home_secret, ip)?;
            home.start_echoing();
            let first_link = laptop.dial(&home.address).await?;
            hear_echo(&first_link, MESSAGE).await?;
            first_link.cut_off();
            sleep(QUIET_TIME).await;
            laptop.endpoint.know_only(&[])?;
            laptop.endpoint.know_only(from_ref(&home.address))?;
            let second_link = laptop.dial(&home.address).await?;
            hear_echo(&second_link, MESSAGE).await
        })?;

        prop_assert_eq!(echo, MESSAGE);
    }

    #[test]
    fn test_know_only_property_a_removed_device_is_cut_off_at_once(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        ip in any_own_ip(),
    ) {
        let (is_heard_before, is_heard_after) =
            build_runtime()?.block_on(async {
                let (laptop, home) =
                    open_pair(&laptop_secret, &home_secret, ip)?;
                home.start_echoing();
                let connection = laptop.dial(&home.address).await?;
                let before = hear_echo(&connection, MESSAGE).await?;
                home.endpoint.know_only(&[])?;
                let after =
                    timeout(QUIET_TIME, hear_echo(&connection, MESSAGE)).await;
                Ok::<_, PeerError>((before == MESSAGE, after.is_ok()))
            })?;

        prop_assert!(is_heard_before);
        prop_assert!(!is_heard_after);
    }
}
