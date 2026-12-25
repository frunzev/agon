use std::fs;

use orchestration_node::identity_store::{
    FileIdentityStore, IdentityStore, IdentityStoreError,
    detect_secure_hardware,
};
use orchestration_node::node::Node;
use orchestration_node::node_error::NodeError;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::test_runner::TestCaseError;
use tempfile::TempDir;

use crate::identity_opening_properties::fake_hardware::{
    HARDWARE_FAULT, broken_hardware, create_device_id,
    open_preferring_hardware, working_hardware,
};
use crate::support::test_device::fail;

const HARDWARE_CASES: u32 = 16;
const LONGEST_FOREIGN_HANDLE: usize = 64;

fn find_device_id(node: &Node) -> Result<Option<String>, TestCaseError> {
    let found = node.find_identity().map_err(fail)?;
    Ok(found.map(|identity| identity.device_id().0))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(HARDWARE_CASES))]

    #[test]
    fn test_prefer_hardware_property_a_new_identity_is_only_kept_sealed(
        hardware in working_hardware(),
    ) {
        let directory = TempDir::new().map_err(fail)?;
        let node =
            open_preferring_hardware(&directory, Some(hardware.share()))?;

        let created = create_device_id(&node)?;
        let peer_secret = node.find_or_create_peer_secret().map_err(fail)?;
        let files = node.device_files();
        prop_assert!(files.sealed_identity_path().exists());
        prop_assert!(files.hardware_key_path().exists());
        prop_assert!(!files.identity_path().exists());
        drop(node);

        let reopened =
            open_preferring_hardware(&directory, Some(hardware.share()))?;
        let kept_secret = reopened.find_or_create_peer_secret();
        prop_assert_eq!(find_device_id(&reopened)?, Some(created));
        prop_assert_eq!(*kept_secret.map_err(fail)?, *peer_secret);
    }

    #[test]
    fn test_derive_store_key_property_another_chip_cannot_read_the_identity(
        hardware in working_hardware(),
        other_chip in working_hardware(),
    ) {
        prop_assume!(hardware.chip_secret != other_chip.chip_secret);
        let directory = TempDir::new().map_err(fail)?;
        let node =
            open_preferring_hardware(&directory, Some(hardware.share()))?;
        create_device_id(&node)?;
        drop(node);

        let moved =
            open_preferring_hardware(&directory, Some(other_chip.share()))?;
        let found = moved.find_identity();

        let is_unreadable = matches!(
            found,
            Err(NodeError::IdentityStore(IdentityStoreError::WrongStoreKey))
        );
        prop_assert!(is_unreadable);
    }

    #[test]
    fn test_detect_secure_hardware_property_a_foreign_handle_opens_nothing(
        foreign_handle in vec(any::<u8>(), 1..=LONGEST_FOREIGN_HANDLE),
    ) {
        let Some(hardware) = detect_secure_hardware() else {
            return Ok(());
        };
        let directory = TempDir::new().map_err(fail)?;
        let node =
            open_preferring_hardware(&directory, Some(hardware.clone()))?;
        let created = create_device_id(&node)?;
        let handle_path = node.device_files().hardware_key_path();
        let own_handle = fs::read(&handle_path).map_err(fail)?;
        drop(node);

        fs::write(&handle_path, &foreign_handle).map_err(fail)?;
        let refused =
            open_preferring_hardware(&directory, Some(hardware.clone()));
        fs::write(&handle_path, &own_handle).map_err(fail)?;
        let restored = open_preferring_hardware(&directory, Some(hardware))?;

        let refusal = refused.err().map(|problem| problem.to_string());
        let refusal = refusal.unwrap_or_default();
        let hardware_fault =
            IdentityStoreError::SecureHardware(String::new()).to_string();
        prop_assert!(refusal.contains(&hardware_fault), "{}", refusal);
        prop_assert_eq!(find_device_id(&restored)?, Some(created));
    }

    #[test]
    fn test_prefer_hardware_property_without_hardware_the_file_is_used(
        _seed in any::<u8>(),
    ) {
        let directory = TempDir::new().map_err(fail)?;
        let node =
            open_preferring_hardware(&directory, None)?;

        let created = create_device_id(&node)?;

        let files = node.device_files();
        let plain_store = FileIdentityStore::new(files.identity_path());
        let stored = plain_store.load_identity().map_err(fail)?;
        let stored_id = stored.map(|identity| identity.device_id().0);
        prop_assert_eq!(stored_id, Some(created));
        prop_assert!(!files.sealed_identity_path().exists());
        prop_assert!(!files.hardware_key_path().exists());
    }

    #[test]
    fn test_upgraded_store_read_slot_property_earlier_secrets_are_found(
        hardware in working_hardware(),
    ) {
        let directory = TempDir::new().map_err(fail)?;
        let earlier =
            open_preferring_hardware(&directory, None)?;
        let created = create_device_id(&earlier)?;
        let peer_secret =
            earlier.find_or_create_peer_secret().map_err(fail)?;
        drop(earlier);

        let upgraded =
            open_preferring_hardware(&directory, Some(hardware.share()))?;

        let kept_secret = upgraded.find_or_create_peer_secret();
        prop_assert_eq!(find_device_id(&upgraded)?, Some(created.clone()));
        prop_assert_eq!(create_device_id(&upgraded)?, created);
        prop_assert_eq!(*kept_secret.map_err(fail)?, *peer_secret);
    }

    #[test]
    fn test_upgraded_store_forget_slot_property_removes_every_copy(
        hardware in working_hardware(),
    ) {
        let directory = TempDir::new().map_err(fail)?;
        let earlier =
            open_preferring_hardware(&directory, None)?;
        let earlier_id = create_device_id(&earlier)?;
        drop(earlier);
        let node =
            open_preferring_hardware(&directory, Some(hardware.share()))?;

        node.forget_identity().map_err(fail)?;
        prop_assert_eq!(find_device_id(&node)?, None);
        prop_assert!(!node.device_files().identity_path().exists());

        prop_assert_ne!(create_device_id(&node)?, earlier_id);
        node.forget_identity().map_err(fail)?;
        prop_assert_eq!(find_device_id(&node)?, None);
        prop_assert!(!node.device_files().sealed_identity_path().exists());
        prop_assert!(node.forget_identity().is_ok());
    }

    #[test]
    fn test_find_or_create_identity_property_a_broken_chip_saves_no_key(
        hardware in broken_hardware(),
    ) {
        let directory = TempDir::new().map_err(fail)?;
        let node =
            open_preferring_hardware(&directory, Some(hardware.share()))?;

        let created = node.find_or_create_identity();

        let problem = created.err().map(|error| error.to_string());
        let problem = problem.unwrap_or_default();
        prop_assert!(problem.ends_with(HARDWARE_FAULT), "{}", problem);
        let files = node.device_files();
        prop_assert!(!files.identity_path().exists());
        prop_assert!(!files.sealed_identity_path().exists());
    }
}
