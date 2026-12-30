use agon_modules::devices::{
    DeviceRegistration, DeviceRole, KnownCallers, PeerAddress,
    list_known_callers,
};
use axum::http::StatusCode;
use chrono::TimeDelta;
use proptest::prelude::*;

use crate::support::server_properties::fixtures::{
    Account, create_account, identity_from_seed, link_address_of, pair_device,
    registration_for,
};
use crate::support::server_properties::pairing_fixtures::{
    approve_path, approve_session, join_session, open_session, parse_code,
    send_join, start_pairing,
};
use crate::support::server_properties::removal_fixtures::revoke;
use crate::support::server_properties::saved_state::read_state;
use crate::support::server_properties::test_client::{TestServer, block_on};

const CASES: u32 = 8;
const FIRST_SEED: u8 = 20;
const JOINER_SEED: u8 = 90;
const JOINER_NAME: &str = "phone";
const CODE_LIFETIME_SECONDS: i64 = 300;
const JOINER_LIFETIME_SECONDS: i64 = 600;
const LONGEST_WAIT_SECONDS: i64 = 900;

#[derive(Clone, Copy, Debug)]
enum Ending {
    Waiting,
    Rejected,
    Cancelled,
}

fn any_ending() -> impl Strategy<Value = Ending> {
    prop_oneof![
        Just(Ending::Waiting),
        Just(Ending::Rejected),
        Just(Ending::Cancelled),
    ]
}

fn callers_of(test: &TestServer) -> KnownCallers {
    list_known_callers(&read_state(test), test.now())
}

fn joiner_registration() -> DeviceRegistration {
    let joiner = identity_from_seed(JOINER_SEED);
    registration_for(&joiner, JOINER_NAME, DeviceRole::Client)
}

fn joiner_address() -> PeerAddress {
    link_address_of(&identity_from_seed(JOINER_SEED))
}

async fn end_with(
    test: &TestServer,
    account: &Account,
    code: &str,
    ending: Ending,
) {
    let session_path = approve_path(code).replace("/approve", "");
    let path = match ending {
        Ending::Waiting => return,
        Ending::Rejected => format!("{session_path}/reject"),
        Ending::Cancelled => format!("{session_path}/cancel"),
    };
    let response = test.post_empty(&account.owner, &path).await;
    assert_eq!(response.status, StatusCode::NO_CONTENT, "{response:?}");
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    #[test]
    fn test_list_known_callers_property_only_trusted_devices_are_known(
        revoked_choices in prop::collection::vec(any::<bool>(), 1..5),
    ) {
        let test = TestServer::start();
        let owner_address = block_on(async {
            let account = create_account(&test).await;
            for (seed, is_revoked) in (FIRST_SEED..).zip(&revoked_choices) {
                let device = identity_from_seed(seed);
                let name = format!("device-{seed}");
                pair_device(
                    &test,
                    &account,
                    &device,
                    &name,
                    DeviceRole::Client,
                )
                .await;
                if *is_revoked {
                    revoke(&test, &account, seed).await;
                }
            }
            link_address_of(&account.owner)
        });

        let known = callers_of(&test).addresses;

        prop_assert!(known.contains(&owner_address));
        for (seed, is_revoked) in (FIRST_SEED..).zip(&revoked_choices) {
            let address = link_address_of(&identity_from_seed(seed));
            prop_assert_eq!(known.contains(&address), !is_revoked);
        }
    }

    #[test]
    fn test_list_known_callers_property_a_code_opens_the_door_once_and_briefly(
        elapsed_seconds in 0..LONGEST_WAIT_SECONDS,
        is_used in any::<bool>(),
        has_commitment in any::<bool>(),
    ) {
        let test = TestServer::start();
        let code = block_on(async {
            let account = create_account(&test).await;
            if !has_commitment {
                return open_session(&test, &account).await.code;
            }
            let code = start_pairing(&test, &account).await.code;
            if is_used {
                join_session(&test, &code, joiner_registration()).await;
            }
            code
        });
        test.clock.advance(TimeDelta::seconds(elapsed_seconds));

        let open_codes = callers_of(&test).open_codes;

        let is_open = has_commitment
            && !is_used
            && elapsed_seconds < CODE_LIFETIME_SECONDS;
        let expected = is_open.then(|| parse_code(&code));
        prop_assert_eq!(open_codes, Vec::from_iter(expected));
    }

    #[test]
    fn test_list_known_callers_property_a_joiner_can_hear_how_it_ended(
        ending in any_ending(),
        elapsed_seconds in 0..LONGEST_WAIT_SECONDS,
    ) {
        let test = TestServer::start();
        block_on(async {
            let account = create_account(&test).await;
            let code = start_pairing(&test, &account).await.code;
            join_session(&test, &code, joiner_registration()).await;
            end_with(&test, &account, &code, ending).await;
        });
        test.clock.advance(TimeDelta::seconds(elapsed_seconds));

        let known = callers_of(&test).addresses;

        prop_assert_eq!(
            known.contains(&joiner_address()),
            elapsed_seconds < JOINER_LIFETIME_SECONDS,
        );
    }

    #[test]
    fn test_list_known_callers_property_an_approved_device_stays_known(
        elapsed_seconds in 0..LONGEST_WAIT_SECONDS,
    ) {
        let test = TestServer::start();
        block_on(async {
            let account = create_account(&test).await;
            let code = start_pairing(&test, &account).await.code;
            let registration = joiner_registration();
            join_session(&test, &code, registration.clone()).await;
            approve_session(&test, &account, &code, &registration).await;
        });
        test.clock.advance(TimeDelta::seconds(elapsed_seconds));

        let known = callers_of(&test).addresses;

        let mention_count = known
            .iter()
            .filter(|address| **address == joiner_address())
            .count();
        prop_assert_eq!(mention_count, 1);
    }

    #[test]
    fn test_register_device_property_a_forged_link_address_is_refused(
        forged_signature in prop::collection::vec(any::<u8>(), 0..80),
        names_another_device in any::<bool>(),
    ) {
        let test = TestServer::start();
        let mut registration = joiner_registration();
        if names_another_device {
            let other = identity_from_seed(FIRST_SEED);
            registration.peer_address =
                registration_for(&other, JOINER_NAME, DeviceRole::Client)
                    .peer_address;
        } else if let Some(address) = &mut registration.peer_address {
            address.signature = forged_signature;
        }

        let response = block_on(async {
            let account = create_account(&test).await;
            let code = start_pairing(&test, &account).await.code;
            send_join(&test, &code, registration).await
        });

        prop_assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
        prop_assert_eq!(callers_of(&test).addresses.len(), 1);
        prop_assert_eq!(callers_of(&test).open_codes.len(), 1);
    }
}
