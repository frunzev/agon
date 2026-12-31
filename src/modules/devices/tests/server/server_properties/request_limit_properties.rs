use agon_modules::devices::{
    DEVICES, DeviceRole, MOST_COUNTED_REQUESTS, StoredState,
};
use agon_shared::ids::DeviceId;
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::support::server_properties::fixtures::{
    create_account, identity_from_seed, pair_device,
};
use crate::support::server_properties::saved_state::restart_after_change;
use crate::support::server_properties::test_client::{TestServer, block_on};

const CASES: u32 = 4;
const BUSY_SEED: u8 = 81;
const MOST_LEFT: usize = 4;
const MOST_BEYOND: usize = 4;

fn use_up_requests(
    state: &mut StoredState,
    device_id: &DeviceId,
    left_count: usize,
) {
    let counted = state.counted_requests.entry(device_id.clone());
    let nonces = counted.or_default();
    let mut number = 0_usize;
    while nonces.len() < MOST_COUNTED_REQUESTS - left_count {
        nonces.insert(format!("made-up-{number}"));
        number += 1;
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    #[test]
    fn test_admit_property_only_the_flooding_device_has_to_wait(
        left_count in 0..MOST_LEFT,
        beyond_count in 1..MOST_BEYOND,
    ) {
        let test = TestServer::start();
        let busy = identity_from_seed(BUSY_SEED);
        let account = block_on(async {
            let account = create_account(&test).await;
            let role = DeviceRole::Client;
            pair_device(&test, &account, &busy, "busy", role).await;
            account
        });
        let test = restart_after_change(&test, |state| {
            use_up_requests(state, &busy.device_id(), left_count);
        });

        let (busy_answers, other_answers) = block_on(async {
            let mut busy_answers = Vec::new();
            let mut other_answers = Vec::new();
            for _ in 0..left_count + beyond_count {
                let answer = test.get(&busy, DEVICES).await;
                busy_answers.push(answer.status);
                let answer = test.get(&account.owner, DEVICES).await;
                other_answers.push(answer.status);
            }
            (busy_answers, other_answers)
        });

        let (answered, refused) = busy_answers.split_at(left_count);
        prop_assert!(answered.iter().all(|status| *status == StatusCode::OK));
        for status in refused {
            prop_assert_eq!(*status, StatusCode::TOO_MANY_REQUESTS);
        }
        for status in other_answers {
            prop_assert_eq!(status, StatusCode::OK);
        }
    }
}
