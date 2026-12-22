use orchestration_node::identity_store::KeychainIdentityStore;
use proptest::prelude::*;

use crate::identity_store_properties::store_desk::open_mock_keychain;

pub fn open_service_stores(
    first_service: &str,
    second_service: &str,
) -> Result<(KeychainIdentityStore, KeychainIdentityStore), TestCaseError> {
    let credential_store = open_mock_keychain()?;
    let first_store =
        KeychainIdentityStore::new(first_service, credential_store.clone());
    let second_store =
        KeychainIdentityStore::new(second_service, credential_store);
    Ok((first_store, second_store))
}
