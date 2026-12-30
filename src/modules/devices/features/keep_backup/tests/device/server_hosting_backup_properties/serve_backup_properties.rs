use serde_json::Value;

use super::backup_fixtures::{pair_backup_device, read_own_standing};
use crate::support::hosting_steps::{PEER_SCHEME_PREFIX, read_status};
use crate::support::json_text::read_text;
use crate::support::server_backups::start_server_backup;
use crate::support::server_hosting_backup_properties::folder_locks::start_backup_in_locked_data_folder;
use crate::support::server_hosting_backup_properties::hosted_files::is_port_free;
use crate::support::test_device::TestDevice;

const NO_STANDING: &str = "none";

fn read_hosted_address_value(device: &TestDevice) -> Result<Value, String> {
    let status = read_status(device)?;
    Ok(status["hosted_server_address"].clone())
}

#[test]
fn test_serve_backup_property_the_standby_names_its_peer_address() {
    let Ok(group) = pair_backup_device() else {
        panic!("the backup device pairs with the hosting device");
    };
    let address_before = read_hosted_address_value(&group.backup);

    let started = start_server_backup(&group.backup);
    let status = read_status(&group.backup);

    assert!(started.is_ok(), "{started:?}");
    assert_eq!(address_before, Ok(Value::Null));
    let Ok(status) = status else {
        panic!("the status answers: {status:?}");
    };
    let address = read_text(&status, "/hosted_server_address");
    let Ok(address) = address else {
        panic!("the standby server has an address: {status}");
    };
    assert!(address.starts_with(PEER_SCHEME_PREFIX), "{address}");
}

#[test]
fn test_serve_backup_property_an_unsaved_record_stops_the_standby() {
    let Ok(group) = pair_backup_device() else {
        panic!("the backup device pairs with the hosting device");
    };
    let locked_start = start_backup_in_locked_data_folder(&group.backup);
    let Ok(locked_start) = locked_start else {
        panic!("the data folder is locked: {locked_start:?}");
    };
    let hosted_address = read_hosted_address_value(&group.backup);
    let standing = read_own_standing(&group.backup);

    assert!(locked_start.refused.is_err(), "{:?}", locked_start.refused);
    assert_eq!(locked_start.unlocked, Ok(()));
    assert_eq!(hosted_address, Ok(Value::Null));
    assert_eq!(standing, Ok(Value::from(NO_STANDING)));
    assert!(is_port_free(group.backup_port));
}
