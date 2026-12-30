use agon_modules::devices::ServerStanding;
use agon_shared::answering::ServerError;
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::support::server_properties::fixtures::create_account;
use crate::support::server_properties::saved_state::read_state;
use crate::support::server_properties::server_group_fixtures::{
    BACKUP_ENDPOINT_FILL, copy_to_backup, join_group, member_for, start_group,
    term_for,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const REPLACEMENT_CASES: u32 = 6;
const NEW_ENDPOINT_FILLS: std::ops::Range<u8> = 20..56;
const TAKEOVER_TERM_NUMBERS: std::ops::Range<u64> = 2..1_000;
const MOST_REPEATS: usize = 3;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REPLACEMENT_CASES))]

    #[test]
    fn test_replace_member_property_the_same_member_changes_nothing(
        repeat_count in 1..=MOST_REPEATS,
    ) {
        let fixture = block_on(start_group());
        let active = &fixture.active;
        let device = &fixture.backup_device;
        let state_before = read_state(active);

        for _repeat in 0..repeat_count {
            let same_member = member_for(
                device,
                &fixture.backup,
                BACKUP_ENDPOINT_FILL,
                active.now(),
            );
            let joined = block_on(join_group(active, device, same_member));
            prop_assert_eq!(joined.status, StatusCode::OK);
        }

        prop_assert_eq!(read_state(active), state_before);
    }

    #[test]
    fn test_replace_member_property_a_new_backup_takes_the_old_place(
        endpoint_fill in NEW_ENDPOINT_FILLS,
    ) {
        let fixture = block_on(start_group());
        let active = &fixture.active;
        let device = &fixture.backup_device;
        let new_backup = TestServer::start();
        let new_member =
            member_for(device, &new_backup, endpoint_fill, active.now());

        let joined =
            block_on(join_group(active, device, new_member.clone()));

        prop_assert_eq!(joined.status, StatusCode::OK);
        let group = read_state(active).server_group;
        prop_assert_eq!(group.members.len(), 2);
        prop_assert_eq!(
            group.find_member_of_device(&device.device_id()),
            Some(&new_member)
        );
        let old_server_id = fixture.backup.server.device_id();
        prop_assert!(group.audit_signers.contains_key(&old_server_id));
        let new_server_id = new_backup.server.device_id();
        prop_assert!(group.audit_signers.contains_key(&new_server_id));
    }

    #[test]
    fn test_replace_member_property_the_active_server_is_never_replaced(
        endpoint_fill in NEW_ENDPOINT_FILLS,
    ) {
        let fixture = block_on(start_group());
        let active = &fixture.active;
        let owner = &fixture.account.owner;
        let other_server = TestServer::start();
        let other_member =
            member_for(owner, &other_server, endpoint_fill, active.now());
        let state_before = read_state(active);

        let joined = block_on(join_group(active, owner, other_member));

        prop_assert_eq!(joined.status, StatusCode::CONFLICT);
        prop_assert_eq!(
            joined.error_message(),
            "this device is the active app server"
        );
        prop_assert_eq!(read_state(active), state_before);
    }

    #[test]
    fn test_record_takeover_property_a_server_only_takes_over_for_itself(
        term_number in TAKEOVER_TERM_NUMBERS,
    ) {
        let fixture = block_on(start_group());
        let backup = &fixture.backup;
        block_on(copy_to_backup(&fixture))?;
        let term_of_active =
            term_for(&fixture.backup_device, &fixture.active, term_number);

        let taken_over = backup.server.take_over(&term_of_active);

        let expected = ServerError::Invalid(
            "an app server can only take over for itself".to_owned(),
        );
        prop_assert_eq!(taken_over, Err(expected));
        prop_assert_eq!(backup.server.standing(), ServerStanding::Backup);
    }

    #[test]
    fn test_record_takeover_property_a_lone_server_has_no_term_to_outrank(
        term_number in TAKEOVER_TERM_NUMBERS,
    ) {
        let test = TestServer::start();
        let account = block_on(create_account(&test));
        let term = term_for(&account.owner, &test, term_number);
        let state_before = read_state(&test);

        let taken_over = test.server.take_over(&term);

        prop_assert!(
            matches!(taken_over, Err(ServerError::Conflict(_))),
            "{taken_over:?}"
        );
        prop_assert_eq!(read_state(&test), state_before);
    }
}
