use orchestration_node::identity_store::{IdentityStore, IdentityStoreError};
use orchestration_security::identity::DeviceIdentity;
use proptest::prelude::*;

use crate::identity_store_properties::store_contract::{
    StoreSnapshot, fill_every_secret, read_snapshot, save_secret_of,
};
use crate::identity_store_properties::store_desk::{
    PeerSecretBytes, SecretKind,
};
use crate::support::test_device::fail;

pub fn check_identity_round_trip(
    store: &dyn IdentityStore,
    identity: &DeviceIdentity,
) -> Result<(), TestCaseError> {
    store.save_identity(identity).map_err(fail)?;

    let loaded = store.load_identity().map_err(fail)?;
    let loaded_secret = loaded.map(|found| *found.secret_bytes());
    prop_assert_eq!(loaded_secret, Some(*identity.secret_bytes()));
    Ok(())
}

pub fn check_peer_secret_loads_as(
    store: &dyn IdentityStore,
    expected_peer_secret: &PeerSecretBytes,
) -> Result<(), TestCaseError> {
    let loaded = store.load_peer_secret().map_err(fail)?;

    prop_assert_eq!(loaded.map(|found| *found), Some(*expected_peer_secret));
    Ok(())
}

pub fn check_peer_secret_round_trip(
    store: &dyn IdentityStore,
    peer_secret: &PeerSecretBytes,
) -> Result<(), TestCaseError> {
    store.save_peer_secret(peer_secret).map_err(fail)?;

    check_peer_secret_loads_as(store, peer_secret)
}

pub fn check_saving_one_secret_keeps_the_others(
    store: &dyn IdentityStore,
    secrets: &StoreSnapshot,
    kind: SecretKind,
    saved_secret: &[u8],
) -> Result<(), TestCaseError> {
    fill_every_secret(store, secrets)?;

    save_secret_of(store, kind, saved_secret)?;

    let expected = secrets.with_secret(kind, Some(saved_secret.to_vec()));
    prop_assert_eq!(read_snapshot(store)?, expected);
    Ok(())
}

pub fn check_identity_load_is_damaged(
    store: &dyn IdentityStore,
) -> Result<(), TestCaseError> {
    let loaded = store.load_identity();

    let is_damaged =
        matches!(loaded, Err(IdentityStoreError::DamagedIdentity));
    prop_assert!(is_damaged);
    Ok(())
}

pub fn check_peer_secret_load_is_damaged(
    store: &dyn IdentityStore,
) -> Result<(), TestCaseError> {
    let loaded = store.load_peer_secret();

    let is_damaged =
        matches!(loaded, Err(IdentityStoreError::DamagedPeerSecret));
    prop_assert!(is_damaged);
    Ok(())
}
