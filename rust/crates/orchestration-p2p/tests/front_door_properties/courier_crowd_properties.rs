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
use tokio::time::timeout;

use crate::any_secret::any_secret;
use crate::courier_properties::any_two_secrets;
use crate::false_courier::{call_courier, open_iroh, read_courier_key};
use crate::own_machine::inside_own_machine;
use crate::relay_post::RelayPost;
use crate::town::{Machine, build_runtime};

const CROWD_CASES: u32 = 4;
const RIDES_PER_CUSTOMER: usize = 16;
const MOST_EXTRA_CALLS: usize = 4;
const PATIENCE: Duration = Duration::from_secs(3);

/// Calls the courier of a device that knows the caller.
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
    fn test_welcome_property_ended_rides_leave_room_for_the_next_call(
        secrets in any_two_secrets(),
        courier_secret in any_secret(),
        extra_calls in 0..=MOST_EXTRA_CALLS,
    ) {
        let (first_count, next_count) = build_runtime()?.block_on(async {
            let caller = Caller::open(&secrets, &courier_secret).await?;
            // The first call also waits until the other courier is there.
            let waking = async {
                while caller.call_at_once(1).await.is_empty() {}
            };
            timeout(PATIENCE * 4, waking)
                .await
                .map_err(|_| PeerError::Unreachable)?;

            let call_count = RIDES_PER_CUSTOMER + extra_calls;
            let first_rides = caller.call_at_once(call_count).await;
            let first_count = first_rides.len();
            for ride in &first_rides {
                ride.close(0_u32.into(), b"");
            }
            drop(first_rides);
            tokio::time::sleep(PATIENCE).await;
            let next_count = caller.call_at_once(1).await.len();
            Ok::<_, PeerError>((first_count, next_count))
        })?;

        prop_assert!(first_count >= RIDES_PER_CUSTOMER - 1, "{first_count}");
        prop_assert!(first_count <= RIDES_PER_CUSTOMER, "{first_count}");
        prop_assert_eq!(next_count, 1, "the device can never call again");
    }
}
