use agon_modules::devices::{
    DeviceRole, KnownCallers, PeerAddress, list_known_callers,
};
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::support::server_properties::fixtures::{
    Account, create_account, identity_from_seed, link_address_of,
    registration_for,
};
use crate::support::server_properties::helper_device::{
    HELPER_SEED, pair_helper,
};
use crate::support::server_properties::pairing_fixtures::{
    approve_path, approve_session, join_session, parse_code, start_pairing,
};
use crate::support::server_properties::removal_fixtures::revoke;
use crate::support::server_properties::saved_state::read_state;
use crate::support::server_properties::test_client::{TestServer, block_on};

const CASES: u32 = 8;
const FIRST_JOINER_SEED: u8 = 60;

#[derive(Clone, Copy, Debug)]
enum Progress {
    Shown,
    Joined,
    Rejected,
}

fn any_progress() -> impl Strategy<Value = Progress> {
    prop_oneof![
        Just(Progress::Shown),
        Just(Progress::Joined),
        Just(Progress::Rejected),
    ]
}

fn callers_of(test: &TestServer) -> KnownCallers {
    list_known_callers(&read_state(test), test.now())
}

async fn open_pairing(
    test: &TestServer,
    starter: &Account,
    joiner_seed: u8,
    progress: Progress,
) -> String {
    let code = start_pairing(test, starter).await.code;
    if matches!(progress, Progress::Shown) {
        return code;
    }
    let joiner = identity_from_seed(joiner_seed);
    let registration = registration_for(&joiner, "joiner", DeviceRole::Client);
    join_session(test, &code, registration).await;
    if matches!(progress, Progress::Rejected) {
        let path = approve_path(&code).replace("/approve", "/reject");
        let response = test.post_empty(&starter.owner, &path).await;
        assert_eq!(response.status, StatusCode::NO_CONTENT, "{response:?}");
    }
    code
}

fn sort_addresses(mut addresses: Vec<PeerAddress>) -> Vec<PeerAddress> {
    addresses.sort_by_key(|address| address.endpoint_public_key);
    addresses
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    #[test]
    fn test_open_pairing_session_property_each_device_has_one_open_pairing(
        earlier in prop::collection::vec(any_progress(), 1..5),
        helper_progress in any_progress(),
    ) {
        let test = TestServer::start();
        let (codes, devices) = block_on(async {
            let account = create_account(&test).await;
            let helper = pair_helper(&test, &account).await;
            let helper_code = open_pairing(
                &test,
                &helper,
                FIRST_JOINER_SEED,
                helper_progress,
            )
            .await;
            for (seed, progress) in
                (FIRST_JOINER_SEED + 1..).zip(&earlier)
            {
                open_pairing(&test, &account, seed, *progress).await;
            }
            let last_code = start_pairing(&test, &account).await.code;
            let owner_address = link_address_of(&account.owner);
            let devices = vec![owner_address, link_address_of(&helper.owner)];
            ([helper_code, last_code], devices)
        });

        let known = callers_of(&test);

        let mut expected_codes = vec![parse_code(&codes[1])];
        let mut expected_addresses = devices;
        if matches!(helper_progress, Progress::Shown) {
            expected_codes.push(parse_code(&codes[0]));
        } else {
            let joiner = identity_from_seed(FIRST_JOINER_SEED);
            expected_addresses.push(link_address_of(&joiner));
        }
        prop_assert_eq!(known.open_codes.len(), expected_codes.len());
        for code in &expected_codes {
            prop_assert!(known.open_codes.contains(code));
        }
        prop_assert_eq!(
            sort_addresses(known.addresses),
            sort_addresses(expected_addresses),
        );
    }

    #[test]
    fn test_withdraw_trust_property_a_removed_device_leaves_no_way_in(
        progress in any_progress(),
        joins_twice in any::<bool>(),
    ) {
        let test = TestServer::start();
        let owner_address = block_on(async {
            let account = create_account(&test).await;
            if joins_twice {
                open_pairing(&test, &account, HELPER_SEED, Progress::Joined)
                    .await;
            }
            let helper = pair_helper(&test, &account).await;
            open_pairing(&test, &helper, FIRST_JOINER_SEED, progress).await;
            revoke(&test, &account, HELPER_SEED).await;
            link_address_of(&account.owner)
        });

        let known = callers_of(&test);

        prop_assert_eq!(known.open_codes, Vec::new());
        prop_assert_eq!(known.addresses, vec![owner_address]);
    }

    #[test]
    fn test_admit_joined_device_property_its_other_requests_are_over(
        revokes_after in any::<bool>(),
    ) {
        let test = TestServer::start();
        let joiner = identity_from_seed(FIRST_JOINER_SEED);
        block_on(async {
            let account = create_account(&test).await;
            let helper = pair_helper(&test, &account).await;
            let progress = Progress::Joined;
            open_pairing(&test, &helper, FIRST_JOINER_SEED, progress).await;
            let code =
                open_pairing(&test, &account, FIRST_JOINER_SEED, progress)
                    .await;
            let registration =
                registration_for(&joiner, "joiner", DeviceRole::Client);
            approve_session(&test, &account, &code, &registration).await;
            if revokes_after {
                revoke(&test, &account, FIRST_JOINER_SEED).await;
            }
        });

        let known = callers_of(&test).addresses;

        let address = link_address_of(&joiner);
        let mention_count =
            known.iter().filter(|known| **known == address).count();
        prop_assert_eq!(mention_count, usize::from(!revokes_after));
        let state = read_state(&test);
        let kept_joins = if revokes_after { 1 } else { 2 };
        prop_assert_eq!(state.joins.len(), kept_joins);
        prop_assert!(state.pairing_sessions.is_empty());
    }
}
