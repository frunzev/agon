use std::net::IpAddr;
use std::slice::from_ref;
use std::time::Duration;

use agon_modules::devices::{EndpointSecret, PeerError};
use proptest::prelude::*;
use tokio::sync::watch;
use tokio::time::{sleep, timeout};

use crate::link::any_secret::any_secret;
use crate::link::front_door_properties::roads::{Loss, build_deaf_road};
use crate::link::front_door_properties::town::{
    Machine, TOWN_PROTOCOL, any_own_ip, build_runtime, hear_echo,
};

const CROWD_CASES: u32 = 4;
const PATIENCE: Duration = Duration::from_secs(3);
const SETTLING_TIME: Duration = Duration::from_millis(300);
const MOST_ANSWERS_TO_ONE_DEVICE: usize = 80;
const MESSAGE: &[u8] = b"are you there";

struct Crowd {
    home: Machine,
    honest: Machine,
    _callers: Vec<Machine>,
    lost_counts: Vec<watch::Receiver<usize>>,
}

async fn gather_silent_crowd(
    silent_secrets: Vec<EndpointSecret>,
    calls_per_silent_caller: usize,
    honest_secret: EndpointSecret,
    home_secret: EndpointSecret,
    ip: IpAddr,
) -> Result<Crowd, PeerError> {
    let home = Machine::open(&home_secret, ip)?;
    let honest = Machine::open(&honest_secret, ip)?;
    honest.endpoint.know_only(from_ref(&home.address))?;
    let mut paired = vec![honest.address.clone()];
    let mut callers = Vec::new();
    for silent_secret in &silent_secrets {
        let caller = Machine::open(silent_secret, ip)?;
        caller.endpoint.know_only(from_ref(&home.address))?;
        paired.push(caller.address.clone());
        callers.push(caller);
    }
    home.endpoint.know_only(&paired)?;
    home.start_echoing();

    let mut lost_counts = Vec::new();
    for caller in &callers {
        let road = build_deaf_road(home.place(), Loss::Homeward)
            .await
            .map_err(PeerError::Stream)?;
        let mut far_home = home.address.clone();
        far_home.direct_addresses = vec![road.entrance];
        for _ in 0..calls_per_silent_caller {
            let endpoint = caller.endpoint.clone();
            let far_home = far_home.clone();
            tokio::spawn(async move {
                endpoint.connect(&far_home, TOWN_PROTOCOL).await
            });
        }
        lost_counts.push(wait_for_first_loss(road.lost_count).await?);
    }
    Ok(Crowd {
        home,
        honest,
        _callers: callers,
        lost_counts,
    })
}

async fn wait_for_first_loss(
    mut lost_count: watch::Receiver<usize>,
) -> Result<watch::Receiver<usize>, PeerError> {
    let first_loss = lost_count.wait_for(|count| *count > 0);
    let has_lost = matches!(timeout(PATIENCE, first_loss).await, Ok(Ok(_)));
    if has_lost {
        return Ok(lost_count);
    }
    Err(PeerError::Unreachable)
}

async fn is_honest_heard(crowd: &Crowd) -> bool {
    let visit = async {
        let connection = crowd.honest.dial(&crowd.home.address).await?;
        hear_echo(&connection, MESSAGE).await
    };
    let echo = timeout(PATIENCE, visit).await;
    matches!(echo, Ok(Ok(heard)) if heard == MESSAGE)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CROWD_CASES))]

    #[test]
    fn test_accept_property_silent_callers_keep_nobody_waiting(
        silent_secrets in prop::collection::vec(
            any_secret(),
            1..=20,
        ),
        honest_secret in any_secret(),
        home_secret in any_secret(),
        ip in any_own_ip(),
    ) {
        let is_heard = build_runtime()?.block_on(async {
            let crowd = gather_silent_crowd(
                silent_secrets,
                1,
                honest_secret,
                home_secret,
                ip,
            );
            Ok::<_, PeerError>(is_honest_heard(&crowd.await?).await)
        })?;

        prop_assert!(is_heard);
    }

    #[test]
    fn test_accept_property_one_device_cannot_take_every_place(
        silent_secret in any_secret(),
        call_count in 65_usize..200,
        honest_secret in any_secret(),
        home_secret in any_secret(),
        ip in any_own_ip(),
    ) {
        let (is_heard, lost_count) = build_runtime()?.block_on(async {
            let crowd = gather_silent_crowd(
                vec![silent_secret],
                call_count,
                honest_secret,
                home_secret,
                ip,
            );
            let crowd = crowd.await?;
            sleep(SETTLING_TIME).await;
            let lost_count = *crowd.lost_counts[0].borrow();
            let is_heard = is_honest_heard(&crowd).await;
            Ok::<_, PeerError>((is_heard, lost_count))
        })?;

        prop_assert!(is_heard);
        prop_assert!(lost_count <= MOST_ANSWERS_TO_ONE_DEVICE);
    }
}
