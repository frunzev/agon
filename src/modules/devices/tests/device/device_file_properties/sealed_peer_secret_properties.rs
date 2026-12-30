use std::fs;

use agon_modules::devices::{IdentityStore, IdentityStoreError};
use proptest::collection::vec;
use proptest::prelude::*;

use crate::device::device_file_properties::device_folder::create_device_folder;
use crate::device::device_file_properties::sealed_store_desk::{
    AGENT_CREDENTIAL_FILE_NAME, PEER_SECRET_FILE_NAME, PEER_SECRET_LENGTH,
    PeerSecretBytes, SEALED_CASE_COUNT, SealedStoreCase, StoredSecret,
    credential_strategy, find_files_holding, open_sealed_store,
    store_in_new_folder,
};
use crate::device::identity_store_properties::store_desk::identity_strategy;
use crate::support::case_folders::list_file_names;
use crate::support::property_failure::fail;
use crate::support::sealed_store_checks::{StoreKey, distinct_keys_strategy};

const MOST_SAVES: usize = 5;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SEALED_CASE_COUNT))]

    #[test]
    fn test_encrypted_file_identity_store_save_peer_secret_property_loads_back(
        key in any::<StoreKey>(),
        peer_secret in any::<PeerSecretBytes>(),
    ) {
        let sealed_case = store_in_new_folder(
            &key,
            &[StoredSecret::PeerSecret(&peer_secret)],
        )?;

        let reopened = open_sealed_store(&sealed_case.folder, &key)?;
        let loaded = reopened.load_peer_secret().map_err(fail)?;

        prop_assert_eq!(loaded.map(|loaded| *loaded), Some(peer_secret));
    }

    #[test]
    fn test_encrypted_file_identity_store_save_peer_secret_property_hides_it(
        key in any::<StoreKey>(),
        peer_secret in any::<PeerSecretBytes>(),
    ) {
        let sealed_case = store_in_new_folder(
            &key,
            &[StoredSecret::PeerSecret(&peer_secret)],
        )?;

        let holding =
            find_files_holding(&sealed_case.folder.data_path, &peer_secret)?;
        prop_assert!(holding.is_empty(), "{:?}", holding);
        let names = list_file_names(&sealed_case.folder.data_path)?;
        prop_assert_eq!(names, vec![PEER_SECRET_FILE_NAME.to_owned()]);
    }

    #[test]
    fn test_encrypted_file_identity_store_save_peer_secret_property_last_wins(
        key in any::<StoreKey>(),
        peer_secrets in vec(any::<PeerSecretBytes>(), 1..MOST_SAVES),
    ) {
        let folder = create_device_folder()?;
        let store = open_sealed_store(&folder, &key)?;

        for peer_secret in &peer_secrets {
            store.save_peer_secret(peer_secret).map_err(fail)?;
        }
        let loaded = store.load_peer_secret().map_err(fail)?;

        let last_saved = peer_secrets.last().copied();
        prop_assert_eq!(loaded.map(|loaded| *loaded), last_saved);
    }

    #[test]
    fn test_encrypted_file_identity_store_load_peer_secret_property_none_first(
        key in any::<StoreKey>(),
        identity in identity_strategy(),
        credential in credential_strategy(),
    ) {
        let SealedStoreCase { folder: _folder, store } = store_in_new_folder(
            &key,
            &[
                StoredSecret::Identity(&identity),
                StoredSecret::AgentCredential(&credential),
            ],
        )?;

        let loaded = store.load_peer_secret().map_err(fail)?;

        prop_assert!(loaded.is_none());
    }

    #[test]
    fn test_encrypted_file_identity_store_load_peer_secret_property_key_bound(
        (key, other_key) in distinct_keys_strategy(),
        peer_secret in any::<PeerSecretBytes>(),
    ) {
        let SealedStoreCase { folder, store } = store_in_new_folder(
            &key,
            &[StoredSecret::PeerSecret(&peer_secret)],
        )?;

        let other_store = open_sealed_store(&folder, &other_key)?;
        let loaded = other_store.load_peer_secret();

        let is_wrong_key =
            matches!(loaded, Err(IdentityStoreError::WrongStoreKey));
        prop_assert!(is_wrong_key, "{:?}", loaded.map(|_| ()));
        prop_assert!(store.load_peer_secret().map_err(fail)?.is_some());
    }

    #[test]
    fn test_encrypted_file_identity_store_load_peer_secret_property_size_bound(
        key in any::<StoreKey>(),
        credential in credential_strategy(),
    ) {
        prop_assume!(credential.len() != PEER_SECRET_LENGTH);
        let SealedStoreCase { folder, store } = store_in_new_folder(
            &key,
            &[StoredSecret::AgentCredential(&credential)],
        )?;
        let credential_path =
            folder.data_path.join(AGENT_CREDENTIAL_FILE_NAME);
        let peer_secret_path = folder.data_path.join(PEER_SECRET_FILE_NAME);
        fs::copy(credential_path, peer_secret_path).map_err(fail)?;

        let loaded = store.load_peer_secret();

        let is_damaged =
            matches!(loaded, Err(IdentityStoreError::DamagedPeerSecret));
        prop_assert!(is_damaged, "{:?}", loaded.map(|_| ()));
    }
}
