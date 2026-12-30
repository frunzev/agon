use proptest::collection::vec;
use proptest::prelude::*;
use proptest::test_runner::TestCaseError;
use serde_json::json;

use super::backup_fixtures::read_own_device_id;
use super::scripted_group_server::{GroupFields, ScriptedGroupServer};
use crate::support::hosting_steps::read_status;
use crate::support::property_failure::fail;
use crate::support::server_hosting_backup_properties::hosted_files::list_left_server_files;
use crate::support::test_device::TestDevice;

const CHOICE_CASES: u32 = 2;
const MOST_OTHER_REQUESTS: usize = 3;
const OTHER_DEVICE_PATTERN: &str = "[a-f0-9]{8}";
const ACTIVE_STANDING: &str = "active";
const BACKUP_STANDING: &str = "backup";

fn describe_group(standing: &str, requested_ids: &[String]) -> GroupFields {
    let mut fields = GroupFields::new();
    fields.insert("standing".to_owned(), json!(standing));
    fields.insert("requested_backups".to_owned(), json!(requested_ids));
    fields
}

fn check_no_copy_after(
    other_ids: &[String],
    seen_standing: &str,
    expected_unread_changes: usize,
) -> Result<(), TestCaseError> {
    let server = ScriptedGroupServer::start_scripted().map_err(fail)?;
    let device = TestDevice::start().map_err(fail)?;
    let creation = server.build_create_account_command().map_err(fail)?;
    device.run(&creation).map_err(fail)?;
    let mut requested_ids = other_ids.to_vec();
    requested_ids.push(read_own_device_id(&device).map_err(fail)?);
    server.change_next_groups(vec![
        describe_group(seen_standing, &requested_ids),
        describe_group(ACTIVE_STANDING, other_ids),
    ]);

    read_status(&device).map_err(fail)?;

    let unread_changes = server.count_unread_changes();
    prop_assert_eq!(unread_changes, expected_unread_changes);
    prop_assert!(list_left_server_files(&device).is_empty());
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CHOICE_CASES))]

    #[test]
    fn test_follow_backup_choice_property_a_withdrawn_request_copies_nothing(
        other_ids in vec(OTHER_DEVICE_PATTERN, 0..=MOST_OTHER_REQUESTS),
    ) {
        check_no_copy_after(&other_ids, ACTIVE_STANDING, 0)?;
    }

    #[test]
    fn test_follow_backup_choice_property_a_backup_server_is_not_followed(
        other_ids in vec(OTHER_DEVICE_PATTERN, 0..=MOST_OTHER_REQUESTS),
    ) {
        check_no_copy_after(&other_ids, BACKUP_STANDING, 1)?;
    }
}
