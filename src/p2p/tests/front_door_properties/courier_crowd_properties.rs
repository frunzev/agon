use std::slice::from_ref;
use std::time::Duration;

use iroh::endpoint::Connection;
use iroh::{Endpoint, EndpointId};
use orchestration_p2p::courier::RelayMap;
use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_address::PeerAddress;
use orchestration_p2p::peer_error::PeerError;
use proptest::prelude::*;
use tokio::task::JoinSet;
use tokio::time::{sleep, timeout};

use crate::any_secret::any_secret;
use crate::courier_properties::any_two_secrets;
use crate::false_courier::{call_courier, open_iroh, read_courier_key};
use crate::own_machine::inside_own_machine;
use crate::relay_post::RelayPost;
use crate::town::{Machine, build_runtime};

const CROWD_CASES: u32 = 4;
const RIDES_PER_CUSTOMER: usize = 16;
const MOST_EXTRA_CALLS: usize = 4;
const LONGEST_RIDE_MILLISECONDS: u64 = 3_000;
const PATIENCE: Duration = Duration::from_secs(5);
const WAKING_TIME: Duration = Duration::from_secs(12);

struct Caller {
    endpoint: Endpoint,
    relays: RelayMap,
    called_key: EndpointId,
    _home: Machine,
    _post: RelayPost,
}

impl Caller {
    async fn open(
        [laptop_secret, home_secret]: &[EndpointSecret; 2],
        courier_secret: &EndpointSecret,
    ) -> Result<Self, PeerError> {
        let post = RelayPost::open().await?;
        let endpoint = open_iroh(**courier_secret, &post.relays).await?;
        let laptop = EndpointKeys::from_secret(laptop_secret);
        let laptop_address = PeerAddress {
            courier_public_key: *endpoint.id().as_bytes(),
            ..laptop.address_at(Vec::new())
        };
        let home = post.open_machine(home_secret, inside_own_machine())?;
        home.endpoint.know_only(from_ref(&laptop_address))?;
        Ok(Self {
            endpoint,
            relays: post.relays.clone(),
            called_key: read_courier_key(&home.address)?,
            _home: home,
            _post: post,
        })
    }

    async fn wake(&self) -> Result<Connection, PeerError> {
        let waking = async {
            loop {
                if let Some(ride) = self.call_at_once(1).await.pop() {
                    return ride;
                }
            }
        };
        timeout(WAKING_TIME, waking)
            .await
            .map_err(|_| PeerError::Unreachable)
    }

    async fn call_at_once(&self, call_count: usize) -> Vec<Connection> {
        let mut calls = JoinSet::new();
        for _ in 0..call_count {
            let endpoint = self.endpoint.clone();
            let relays = self.relays.clone();
            let called_key = self.called_key;
            calls.spawn(async move {
                let calling = call_courier(&endpoint, &relays, called_key);
                timeout(PATIENCE, calling).await.ok()?.ok()
            });
        }
        calls.join_all().await.into_iter().flatten().collect()
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CROWD_CASES))]

    #[test]
    fn test_welcome_property_a_customer_has_a_fixed_number_of_rides(
        secrets in any_two_secrets(),
        courier_secret in any_secret(),
        extra_calls in 1..=MOST_EXTRA_CALLS,
    ) {
        let ride_count = build_runtime()?.block_on(async {
            let caller = Caller::open(&secrets, &courier_secret).await?;
            let _first_ride = caller.wake().await?;
            let call_count = RIDES_PER_CUSTOMER + extra_calls;
            let rides = caller.call_at_once(call_count).await;
            Ok::<_, PeerError>(1 + rides.len())
        })?;

        prop_assert_eq!(ride_count, RIDES_PER_CUSTOMER);
    }

    #[test]
    fn test_welcome_property_a_long_ride_keeps_the_way_for_the_next_calls(
        secrets in any_two_secrets(),
        courier_secret in any_secret(),
        next_calls in 1..RIDES_PER_CUSTOMER,
        riding_milliseconds in 0..LONGEST_RIDE_MILLISECONDS,
    ) {
        let next_count = build_runtime()?.block_on(async {
            let caller = Caller::open(&secrets, &courier_secret).await?;
            let _first_ride = caller.wake().await?;
            sleep(Duration::from_millis(riding_milliseconds)).await;
            Ok::<_, PeerError>(caller.call_at_once(next_calls).await.len())
        })?;

        prop_assert_eq!(next_count, next_calls);
    }

    #[test]
    fn test_welcome_property_ended_rides_leave_room_for_the_next_call(
        secrets in any_two_secrets(),
        courier_secret in any_secret(),
    ) {
        let is_welcome_again = build_runtime()?.block_on(async {
            let caller = Caller::open(&secrets, &courier_secret).await?;
            let mut rides = vec![caller.wake().await?];
            rides.extend(caller.call_at_once(RIDES_PER_CUSTOMER).await);
            for ride in &rides {
                ride.close(0_u32.into(), b"");
            }
            drop(rides);
            Ok::<_, PeerError>(caller.wake().await.is_ok())
        })?;

        prop_assert!(is_welcome_again, "the device can never call again");
    }
}
