use std::slice::from_ref;
use std::time::Duration;

use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::front_door::FrontDoor;
use orchestration_p2p::peer_error::PeerError;
use proptest::prelude::*;
use tokio::time::{pause, resume, sleep};

use crate::town::{Machine, any_own_ip, build_runtime, pair};

const ANSWERING_CASES: u32 = 8;
const ANSWERING_TIME: Duration = Duration::from_millis(300);
const MOST_DEVICES: usize = 4;

fn any_different_secrets(
    count: impl Into<prop::collection::SizeRange>,
) -> impl Strategy<Value = Vec<EndpointSecret>> {
    prop::collection::btree_set(any::<[u8; 32]>(), count)
        .prop_map(|seeds| seeds.into_iter().map(EndpointSecret::new).collect())
}

async fn search_known_devices(
    front_door: &FrontDoor,
) -> Result<(), PeerError> {
    let front_door = front_door.clone();
    let searching =
        tokio::spawn(async move { front_door.find_known_devices().await });
    sleep(ANSWERING_TIME).await;
    pause();
    searching.await.map_err(|_| PeerError::EndpointClosed)?;
    resume();
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(ANSWERING_CASES))]

    #[test]
    fn test_has_answered_property_the_latest_search_decides(
        secrets in any_different_secrets(1..=1 + MOST_DEVICES),
        rounds in prop::collection::vec(any::<[bool; MOST_DEVICES]>(), 1..4),
        ip in any_own_ip(),
    ) {
        let device_secrets = &secrets[1..];

        let answers = build_runtime()?.block_on(async {
            let own = Machine::open(&secrets[0], ip)?;
            let mut answers = Vec::new();
            for presences in &rounds {
                let mut present_devices = Vec::new();
                let mut addresses = Vec::new();
                for (secret, is_present) in
                    device_secrets.iter().zip(presences)
                {
                    let device = Machine::open(secret, ip)?;
                    device.endpoint.know_only(from_ref(&own.address))?;
                    addresses.push(device.address.clone());
                    if *is_present {
                        present_devices.push(device);
                    }
                }
                own.endpoint.know_only(&addresses)?;

                search_known_devices(&own.front_door).await?;

                let mut have_answered = Vec::new();
                for address in &addresses {
                    have_answered.push(
                        own.front_door
                            .has_answered(&address.endpoint_public_key),
                    );
                }
                answers.push(have_answered);
            }
            Ok::<_, PeerError>(answers)
        })?;

        for (have_answered, presences) in answers.iter().zip(&rounds) {
            prop_assert_eq!(
                have_answered.as_slice(),
                &presences[..device_secrets.len()]
            );
        }
    }

    #[test]
    fn test_has_answered_property_every_endpoint_of_the_machine_counts(
        secrets in any_different_secrets(4),
        ip in any_own_ip(),
    ) {
        let (before, after) = build_runtime()?.block_on(async {
            let first = Machine::open(&secrets[0], ip)?;
            let second =
                Machine::open_behind(first.front_door.clone(), &secrets[1])?;
            let known_by_first = Machine::open(&secrets[2], ip)?;
            let known_by_second = Machine::open(&secrets[3], ip)?;
            pair(&first, &known_by_first)?;
            pair(&second, &known_by_second)?;
            let read_answers = || {
                [&known_by_first, &known_by_second].map(|device| {
                    let key = &device.address.endpoint_public_key;
                    first.front_door.has_answered(key)
                })
            };

            let before = read_answers();
            first.front_door.find_known_devices().await;
            Ok::<_, PeerError>((before, read_answers()))
        })?;

        prop_assert_eq!(before, [false, false]);
        prop_assert_eq!(after, [true, true]);
    }
}
