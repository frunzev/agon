use std::fs;
use std::os::unix::fs::PermissionsExt;

use proptest::prelude::*;
use proptest::sample::select;
use proptest::test_runner::TestCaseError;
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::device::identity_opening_properties::fake_hardware::{
    ChipHealth, FakeHardware, HARDWARE_FAULT, broken_hardware,
    working_hardware,
};
use crate::device::identity_opening_properties::identity_files::StoreKey;
use crate::device::identity_opening_properties::moved_folder::{
    KeyedDevice, REFUSE, SET_ASIDE, any_device, is_refused,
    planted_file_names, two_devices,
};
use crate::support::folder_contents::{FolderContents, read_folder_contents};
use crate::support::property_failure::fail;

const MOVE_CASES: u32 = 4;
const MOST_KEY_REQUESTS: usize = 3;
const SET_ASIDE_FOLDER_START: &str = "from-another-device-";
const LOCK_FILE_NAME: &str = "data-folder.lock";
const IMMOVABLE_FOLDER_NAME: &str = "immovable-folder";
const READ_ONLY_MODE: u32 = 0o555;
const OWNER_MODE: u32 = 0o755;

fn find_name_set_aside(file_name: &str) -> Option<&str> {
    let inside = file_name.strip_prefix(SET_ASIDE_FOLDER_START)?;
    let (_folder_id, earlier_name) = inside.split_once('/')?;
    Some(earlier_name)
}

fn list_files_set_aside(contents: &FolderContents) -> FolderContents {
    let mut files_set_aside = FolderContents::new();
    for (file_name, content) in contents {
        if let Some(earlier_name) = find_name_set_aside(file_name) {
            files_set_aside.insert(earlier_name.to_owned(), content.clone());
        }
    }
    files_set_aside
}

fn list_missing_files(
    folder: &TempDir,
    contents_before: &FolderContents,
) -> Result<Vec<String>, TestCaseError> {
    let contents_after = read_folder_contents(folder.path())?;
    let mut missing_files = Vec::new();
    for file_name in contents_before.keys() {
        if !contents_after.contains_key(file_name) {
            missing_files.push(file_name.clone());
        }
    }
    Ok(missing_files)
}

fn change_mode(folder: &TempDir, mode: u32) -> Result<(), TestCaseError> {
    let immovable_folder = folder.path().join(IMMOVABLE_FOLDER_NAME);
    let permissions = fs::Permissions::from_mode(mode);
    fs::set_permissions(immovable_folder, permissions).map_err(fail)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(MOVE_CASES))]

    #[test]
    fn test_is_data_of_another_device_property_it_stays_shut(
        (old_device, new_device) in two_devices(),
        planted in planted_file_names(),
    ) {
        let folder = old_device.leave_paired_folder(&planted)?;
        let contents_before = read_folder_contents(folder.path())?;

        let started = new_device.start_in(&folder, REFUSE);

        prop_assert!(is_refused(started));
        let contents_after = read_folder_contents(folder.path())?;
        prop_assert_eq!(contents_after, contents_before);
    }

    #[test]
    fn test_is_data_of_another_device_property_unpaired_data_counts_too(
        old_key in any::<StoreKey>(),
        new_key in any::<StoreKey>(),
    ) {
        prop_assume!(old_key != new_key);
        let folder = TempDir::new().map_err(fail)?;
        let old_device = KeyedDevice::with_given_key(old_key);
        let new_device = KeyedDevice::with_given_key(new_key);
        let node = old_device.start_in(&folder, REFUSE).map_err(fail)?;
        drop(node);

        let refused = new_device.start_in(&folder, REFUSE);
        let started = new_device.start_in(&folder, SET_ASIDE);

        prop_assert!(is_refused(refused));
        prop_assert!(started.is_ok());
    }

    #[test]
    fn test_move_into_own_folder_property_keeps_every_file(
        (old_device, new_device) in two_devices(),
        planted in planted_file_names(),
    ) {
        let folder = old_device.leave_paired_folder(&planted)?;
        let mut contents_before = read_folder_contents(folder.path())?;
        contents_before.remove(LOCK_FILE_NAME);

        let node = new_device.start_in(&folder, SET_ASIDE).map_err(fail)?;
        let status = node.run(&json!({ "command": "status" })).map_err(fail)?;
        drop(node);

        prop_assert_eq!(&status["account"], &Value::Null);
        let contents_after = read_folder_contents(folder.path())?;
        let files_set_aside = list_files_set_aside(&contents_after);
        prop_assert_eq!(files_set_aside, contents_before);
    }

    #[test]
    fn test_set_aside_if_told_property_own_data_never_moves(
        device in any_device(),
        planted in planted_file_names(),
    ) {
        let folder = device.leave_paired_folder(&planted)?;
        let contents_before = read_folder_contents(folder.path())?;

        let node = device.start_in(&folder, SET_ASIDE).map_err(fail)?;
        drop(node);

        let missing_files = list_missing_files(&folder, &contents_before)?;
        prop_assert!(missing_files.is_empty(), "{:?}", missing_files);
    }

    #[test]
    fn test_derive_store_key_property_one_chip_fault_moves_nothing(
        chip in working_hardware(),
        failing_request in 0..MOST_KEY_REQUESTS,
        other_device_data in select(vec![REFUSE, SET_ASIDE]),
        planted in planted_file_names(),
    ) {
        let own_device = KeyedDevice::with_chip(&chip);
        let folder = own_device.leave_paired_folder(&planted)?;
        let contents_before = read_folder_contents(folder.path())?;

        let stumbling_device =
            KeyedDevice::with_stumbling_chip(&chip, failing_request);
        let node = stumbling_device
            .start_in(&folder, other_device_data)
            .map_err(fail)?;
        drop(node);

        let missing_files = list_missing_files(&folder, &contents_before)?;
        prop_assert!(missing_files.is_empty(), "{:?}", missing_files);
    }

    #[test]
    fn test_derive_store_key_property_a_failing_chip_moves_nothing(
        failing_chip in broken_hardware(),
        other_device_data in select(vec![REFUSE, SET_ASIDE]),
        planted in planted_file_names(),
    ) {
        let working_chip = FakeHardware {
            health: ChipHealth::Working,
            ..failing_chip.clone()
        };
        let working_device = KeyedDevice::with_chip(&working_chip);
        let folder = working_device.leave_paired_folder(&planted)?;
        let contents_before = read_folder_contents(folder.path())?;

        let failing_device = KeyedDevice::with_chip(&failing_chip);
        let started = failing_device.start_in(&folder, other_device_data);

        let refusal = started.err().unwrap_or_default();
        prop_assert!(refusal.ends_with(HARDWARE_FAULT), "{}", refusal);
        let contents_after = read_folder_contents(folder.path())?;
        prop_assert_eq!(contents_after, contents_before);
    }

    #[test]
    fn test_list_names_in_moving_order_property_a_stopped_move_asks_again(
        (old_device, new_device) in two_devices(),
        planted in planted_file_names(),
    ) {
        let folder = old_device.leave_paired_folder(&planted)?;
        let contents_before = read_folder_contents(folder.path())?;
        fs::create_dir(folder.path().join(IMMOVABLE_FOLDER_NAME))?;

        change_mode(&folder, READ_ONLY_MODE)?;
        let stopped = new_device.start_in(&folder, SET_ASIDE);
        let asked_again = new_device.start_in(&folder, REFUSE);
        change_mode(&folder, OWNER_MODE)?;
        let finished = new_device.start_in(&folder, SET_ASIDE);

        prop_assert!(stopped.is_err());
        prop_assert!(is_refused(asked_again));
        prop_assert!(finished.is_ok());
        drop(finished);
        let contents_after = read_folder_contents(folder.path())?;
        let kept_contents: Vec<Vec<u8>> =
            contents_after.into_values().collect();
        for (file_name, content) in contents_before {
            prop_assert!(kept_contents.contains(&content), "{}", file_name);
        }
    }
}
