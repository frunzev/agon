use agon_modules::devices::{DeviceRole, ServerMember};
use agon_shared::answering::ServerError;
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::support::server_properties::fixtures::{
    create_account, identity_from_seed, pair_device,
};
use crate::support::server_properties::requeue_fixtures::revoke_runner;
use crate::support::server_properties::saved_state::read_state;
use crate::support::server_properties::server_group_fixtures::{
    ACTIVE_ENDPOINT_FILL, BACKUP_ENDPOINT_FILL, FOUNDING_TERM_NUMBER,
    address_with_key, found_group_on, join_group, member_for, start_group,
    term_for,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const REFUSAL_CASES: u32 = 6;
const OTHER_DEVICE_SEEDS: std::ops::Range<u8> = 100..200;
const NEW_ENDPOINT_FILLS: std::ops::Range<u8> = 20..56;
const MOST_TERM_NUMBER: u64 = 1_000;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REFUSAL_CASES))]

    #[test]
    fn test_found_group_property_a_group_is_founded_once(
        endpoint_fill in NEW_ENDPOINT_FILLS,
    ) {
        let test = TestServer::start();
        let account = block_on(create_account(&test));
        found_group_on(&test, &account);
        let state_before = read_state(&test);
        let founder =
            member_for(&account.owner, &test, endpoint_fill, test.now());
        let term = term_for(&account.owner, &test, FOUNDING_TERM_NUMBER);

        let refounded = test.server.found_group(&founder, &term);

        let expected = ServerError::Conflict(
            "the app server group already exists".to_owned(),
        );
        prop_assert_eq!(refounded, Err(expected));
        prop_assert_eq!(read_state(&test), state_before);
    }

    #[test]
    fn test_found_group_property_only_this_server_founds_in_term_one(
        later_number in (FOUNDING_TERM_NUMBER + 1)..MOST_TERM_NUMBER,
        names_other_member in any::<bool>(),
    ) {
        let test = TestServer::start();
        let other = TestServer::start();
        let account = block_on(create_account(&test));
        let owner = &account.owner;
        let own_member =
            member_for(owner, &test, ACTIVE_ENDPOINT_FILL, test.now());
        let other_member =
            member_for(owner, &other, ACTIVE_ENDPOINT_FILL, test.now());
        let own_term = term_for(owner, &test, FOUNDING_TERM_NUMBER);
        let (founder, term) = if names_other_member {
            (other_member, own_term)
        } else {
            (own_member, term_for(owner, &test, later_number))
        };

        let founded = test.server.found_group(&founder, &term);

        prop_assert!(
            matches!(founded, Err(ServerError::Invalid(_))),
            "{founded:?}"
        );
        prop_assert_eq!(read_state(&test).server_group.term, None);
    }

    #[test]
    fn test_register_member_property_a_server_stays_with_its_device(
        other_seed in OTHER_DEVICE_SEEDS,
        endpoint_fill in NEW_ENDPOINT_FILLS,
    ) {
        let fixture = block_on(start_group());
        let active = &fixture.active;
        let other = identity_from_seed(other_seed);
        block_on(pair_device(
            active,
            &fixture.account,
            &other,
            "other-mac",
            DeviceRole::Client,
        ));
        let group_before = read_state(active).server_group;
        let taken_member =
            member_for(&other, &fixture.backup, endpoint_fill, active.now());

        let response = block_on(join_group(active, &other, taken_member));

        prop_assert_eq!(response.status, StatusCode::CONFLICT);
        prop_assert_eq!(
            response.error_message(),
            "the app server belongs to another device"
        );
        prop_assert_eq!(read_state(active).server_group, group_before);
    }

    #[test]
    fn test_register_member_property_an_unsigned_address_is_refused(
        endpoint_fill in NEW_ENDPOINT_FILLS,
    ) {
        let fixture = block_on(start_group());
        let active = &fixture.active;
        let device = &fixture.backup_device;
        let signed_member = member_for(
            device,
            &fixture.backup,
            BACKUP_ENDPOINT_FILL,
            active.now(),
        );
        let moved_member = ServerMember {
            address: address_with_key(endpoint_fill),
            ..signed_member
        };
        let group_before = read_state(active).server_group;

        let response = block_on(join_group(active, device, moved_member));

        prop_assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
        prop_assert_eq!(
            response.error_message(),
            "the server address does not match its key"
        );
        prop_assert_eq!(read_state(active).server_group, group_before);
    }

    #[test]
    fn test_trusted_client_property_untrusted_devices_keep_no_backup(
        other_seed in OTHER_DEVICE_SEEDS,
        endpoint_fill in NEW_ENDPOINT_FILLS,
    ) {
        let fixture = block_on(start_group());
        let active = &fixture.active;
        let account = &fixture.account;
        let runner = identity_from_seed(other_seed);
        let role = DeviceRole::Runner;
        block_on(pair_device(active, account, &runner, "gpu-box", role));
        let revoked = &fixture.backup_device;
        let revocation = block_on(revoke_runner(active, account, revoked));
        prop_assert_eq!(revocation, StatusCode::OK);
        let group_before = read_state(active).server_group;

        for device in [&runner, revoked] {
            let server = TestServer::start();
            let member =
                member_for(device, &server, endpoint_fill, active.now());
            let registered =
                active.server.register_member(&device.device_id(), &member);

            prop_assert!(
                matches!(registered, Err(ServerError::Forbidden(_))),
                "{registered:?}"
            );
        }
        prop_assert_eq!(read_state(active).server_group, group_before);
    }
}
