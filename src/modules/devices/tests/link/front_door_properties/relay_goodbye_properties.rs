use std::future::pending;
use std::io;
use std::net::Ipv4Addr;
use std::slice::from_ref;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use agon_modules::devices::{
    EndpointKeys, EndpointSecret, FrontDoor, NetworkReach, PeerError,
};
use iroh::{RelayMap, RelayUrl};
use iroh_relay::RelayConfig;
use proptest::collection::vec;
use proptest::prelude::*;
use tokio::net::TcpListener;
use tokio::time::{Instant, sleep};

use crate::link::any_secret::any_secret;
use crate::link::front_door_properties::linked_pair::on_another_network;
use crate::link::front_door_properties::town::{
    ANY_PORT, Machine, TOWN_PROTOCOL, build_runtime,
};
use crate::link::own_machine::OWN_IP;

const GOODBYE_CASES: u32 = 2;
const MACHINES: usize = 8;
const LONGEST_VISIT: u64 = 1_600;
const LAST_CALL: Duration = Duration::from_millis(500);
const WATCHED: Duration = Duration::from_secs(4);

type CallTimes = Arc<Mutex<Vec<Instant>>>;

async fn open_closing_relay(times: &CallTimes) -> io::Result<RelayMap> {
    let waiting = TcpListener::bind((Ipv4Addr::LOCALHOST, ANY_PORT)).await?;
    let url = format!("http://{}", waiting.local_addr()?);
    let url: RelayUrl = url.parse().map_err(io::Error::other)?;
    let times = Arc::clone(times);
    tokio::spawn(async move {
        while let Ok((caller, _address)) = waiting.accept().await {
            drop(caller);
            let mut times =
                times.lock().unwrap_or_else(PoisonError::into_inner);
            times.push(Instant::now());
        }
        pending::<()>().await;
    });
    Ok(RelayMap::from(RelayConfig::new(url, None)))
}

async fn count_late_calls(
    secrets: [EndpointSecret; 2],
    time_on: Duration,
) -> Result<[usize; 2], PeerError> {
    let times = CallTimes::default();
    let relays = open_closing_relay(&times)
        .await
        .map_err(PeerError::Socket)?;
    let front_door = FrontDoor::open(OWN_IP, &[], on_another_network())?;
    front_door.send_couriers_through(relays);
    let laptop = Machine::open_behind(front_door, &secrets[0])?;
    let home = EndpointKeys::from_secret(&secrets[1]).address_at(Vec::new());
    laptop.endpoint.know_only(from_ref(&home))?;
    let endpoint = Arc::clone(&laptop.endpoint);
    tokio::spawn(async move {
        let _outcome = endpoint.connect(&home, TOWN_PROTOCOL).await;
    });

    sleep(time_on).await;
    laptop.front_door.set_reach(NetworkReach::SameNetworkOnly);
    let last_call = Instant::now() + LAST_CALL;
    sleep(WATCHED).await;

    let times = times.lock().unwrap_or_else(PoisonError::into_inner);
    let late = times.iter().filter(|time| **time > last_call).count();
    Ok([times.len() - late, late])
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GOODBYE_CASES))]

    #[test]
    fn test_set_reach_property_a_relay_turned_off_is_never_called_again(
        visits in vec(
            ([any_secret(), any_secret()], 0..LONGEST_VISIT),
            MACHINES,
        ),
    ) {
        let counts = build_runtime()?.block_on(async {
            let mut watching = Vec::new();
            for (secrets, time_on) in visits {
                let time_on = Duration::from_millis(time_on);
                watching.push(tokio::spawn(count_late_calls(
                    secrets, time_on,
                )));
            }
            let mut counts = Vec::new();
            for watched in watching {
                counts.push(watched.await.map_err(io::Error::other)?);
            }
            Ok::<_, io::Error>(counts)
        })?;

        let mut early_calls = 0;
        for count in counts {
            let [early, late] = count?;
            early_calls += early;
            prop_assert_eq!(late, 0);
        }
        prop_assert!(early_calls > 0);
    }
}
