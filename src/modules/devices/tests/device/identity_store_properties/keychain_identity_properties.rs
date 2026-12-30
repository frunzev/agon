use agon_modules::devices::{IdentityStore, PEER_SECRET_LENGTH};
use agon_shared::encryption::IDENTITY_SECRET_LENGTH;
use proptest::collection::vec;
use proptest::prelude::*;

use crate::device::identity_store_properties::save_and_load_contract::{
    check_identity_load_is_damaged, check_identity_round_trip,
    check_peer_secret_load_is_damaged, check_peer_secret_loads_as,
    check_peer_secret_round_trip, check_saving_one_secret_keeps_the_others,
};
use crate::device::identity_store_properties::shared_keychain::open_service_stores;
use crate::device::identity_store_properties::store_contract::{
    StoreSnapshot, fill_every_secret, full_snapshot_strategy, read_snapshot,
    secret_in,
};
use crate::device::identity_store_properties::store_desk::{
    SECRET_KINDS, STORE_CASE_COUNT, SecretKind, TEST_SERVICE_NAME,
    identity_strategy, open_keychain_desk, peer_secret_strategy,
    service_name_strategy, wrong_length_strategy,
};
use crate::support::property_failure::fail;

const SHORTEST_SEARCHABLE_SECRET: usize = 16;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(STORE_CASE_COUNT))]

    #[test]
    fn test_keychain_identity_store_new_property_keeps_the_service_name(
        service_name in service_name_strategy(),
        secrets in full_snapshot_strategy(),
    ) {
        let desk = open_keychain_desk(&service_name)?;

        fill_every_secret(&desk.store, &secrets)?;

        prop_assert_eq!(
            desk.read_planted(SecretKind::Identity)?,
            secrets.identity,
        );
        prop_assert_eq!(
            desk.read_planted(SecretKind::PeerSecret)?,
            secrets.peer_secret,
        );
        prop_assert_eq!(
            desk.read_planted(SecretKind::AgentCredential)?,
            secrets.agent_credential,
        );
    }

    #[test]
    fn test_keychain_identity_store_new_property_services_stay_apart(
        first_service in service_name_strategy(),
        second_service in service_name_strategy(),
        secrets in full_snapshot_strategy(),
    ) {
        prop_assume!(first_service != second_service);
        let (first_store, second_store) =
            open_service_stores(&first_service, &second_service)?;

        fill_every_secret(&first_store, &secrets)?;

        let second_snapshot = read_snapshot(&second_store)?;
        prop_assert_eq!(second_snapshot, StoreSnapshot::default());
        prop_assert_eq!(read_snapshot(&first_store)?, secrets);
    }

    #[test]
    fn test_keychain_identity_store_new_property_debug_hides_secrets(
        service_name in service_name_strategy(),
        secrets in full_snapshot_strategy(),
    ) {
        let desk = open_keychain_desk(&service_name)?;
        fill_every_secret(&desk.store, &secrets)?;

        let description = format!("{:?}", desk.store);

        let quoted_service_name = format!("{service_name:?}");
        prop_assert!(description.contains(&quoted_service_name));
        for kind in SECRET_KINDS {
            let secret = secret_in(&secrets, kind).unwrap_or_default();
            if secret.len() < SHORTEST_SEARCHABLE_SECRET {
                continue;
            }
            let listed_secret = format!("{secret:?}");
            prop_assert!(!description.contains(&hex::encode(&secret)));
            prop_assert!(!description.contains(&listed_secret));
        }
    }

    #[test]
    fn test_keychain_identity_store_save_identity_property_load_returns_it(
        identity in identity_strategy(),
    ) {
        let desk = open_keychain_desk(TEST_SERVICE_NAME)?;

        check_identity_round_trip(&desk.store, &identity)?;
    }

    #[test]
    fn test_keychain_identity_store_save_identity_property_last_save_wins(
        first_identity in identity_strategy(),
        second_identity in identity_strategy(),
    ) {
        let desk = open_keychain_desk(TEST_SERVICE_NAME)?;

        desk.store.save_identity(&first_identity).map_err(fail)?;
        desk.store.save_identity(&second_identity).map_err(fail)?;

        let stored = desk.read_planted(SecretKind::Identity)?;
        prop_assert_eq!(stored, Some(second_identity.secret_bytes().to_vec()));
    }

    #[test]
    fn test_keychain_identity_store_save_identity_property_keeps_others(
        secrets in full_snapshot_strategy(),
        identity in identity_strategy(),
    ) {
        let desk = open_keychain_desk(TEST_SERVICE_NAME)?;
        let identity_secret = identity.secret_bytes();

        check_saving_one_secret_keeps_the_others(
            &desk.store,
            &secrets,
            SecretKind::Identity,
            identity_secret.as_slice(),
        )?;
    }

    #[test]
    fn test_keychain_identity_store_load_identity_property_reads_planted(
        planted in vec(any::<u8>(), IDENTITY_SECRET_LENGTH),
    ) {
        let desk = open_keychain_desk(TEST_SERVICE_NAME)?;
        desk.plant(SecretKind::Identity, &planted)?;

        let loaded = desk.store.load_identity().map_err(fail)?;

        let loaded_secret = loaded.map(|found| found.secret_bytes().to_vec());
        prop_assert_eq!(loaded_secret, Some(planted));
    }

    #[test]
    fn test_keychain_identity_store_load_identity_property_wrong_size_damaged(
        planted in wrong_length_strategy(IDENTITY_SECRET_LENGTH),
    ) {
        let desk = open_keychain_desk(TEST_SERVICE_NAME)?;
        desk.plant(SecretKind::Identity, &planted)?;

        check_identity_load_is_damaged(&desk.store)?;

        let still_stored = desk.read_planted(SecretKind::Identity)?;
        prop_assert_eq!(still_stored, Some(planted));
    }

    #[test]
    fn test_keychain_identity_store_load_identity_property_absent_is_none(
        peer_secret in peer_secret_strategy(),
    ) {
        let desk = open_keychain_desk(TEST_SERVICE_NAME)?;
        desk.store.save_peer_secret(&peer_secret).map_err(fail)?;

        let loaded = desk.store.load_identity().map_err(fail)?;

        prop_assert!(loaded.is_none());
        prop_assert_eq!(desk.read_planted(SecretKind::Identity)?, None);
    }

    #[test]
    fn test_keychain_identity_store_save_peer_secret_property_round_trip(
        peer_secret in peer_secret_strategy(),
    ) {
        let desk = open_keychain_desk(TEST_SERVICE_NAME)?;

        check_peer_secret_round_trip(&desk.store, &peer_secret)?;
    }

    #[test]
    fn test_keychain_identity_store_save_peer_secret_property_last_save_wins(
        first_secret in peer_secret_strategy(),
        second_secret in peer_secret_strategy(),
    ) {
        let desk = open_keychain_desk(TEST_SERVICE_NAME)?;

        desk.store.save_peer_secret(&first_secret).map_err(fail)?;
        desk.store.save_peer_secret(&second_secret).map_err(fail)?;

        let stored = desk.read_planted(SecretKind::PeerSecret)?;
        prop_assert_eq!(stored, Some(second_secret.to_vec()));
    }

    #[test]
    fn test_keychain_identity_store_save_peer_secret_property_keeps_others(
        secrets in full_snapshot_strategy(),
        peer_secret in peer_secret_strategy(),
    ) {
        let desk = open_keychain_desk(TEST_SERVICE_NAME)?;

        check_saving_one_secret_keeps_the_others(
            &desk.store,
            &secrets,
            SecretKind::PeerSecret,
            &peer_secret,
        )?;
    }

    #[test]
    fn test_keychain_identity_store_load_peer_secret_property_reads_planted(
        planted in peer_secret_strategy(),
    ) {
        let desk = open_keychain_desk(TEST_SERVICE_NAME)?;
        desk.plant(SecretKind::PeerSecret, &planted)?;

        check_peer_secret_loads_as(&desk.store, &planted)?;
    }

    #[test]
    fn test_keychain_identity_store_load_peer_secret_property_wrong_size(
        planted in wrong_length_strategy(PEER_SECRET_LENGTH),
    ) {
        let desk = open_keychain_desk(TEST_SERVICE_NAME)?;
        desk.plant(SecretKind::PeerSecret, &planted)?;

        check_peer_secret_load_is_damaged(&desk.store)?;

        let still_stored = desk.read_planted(SecretKind::PeerSecret)?;
        prop_assert_eq!(still_stored, Some(planted));
    }

    #[test]
    fn test_keychain_identity_store_load_peer_secret_property_absent_none(
        identity in identity_strategy(),
    ) {
        let desk = open_keychain_desk(TEST_SERVICE_NAME)?;
        desk.store.save_identity(&identity).map_err(fail)?;

        let loaded = desk.store.load_peer_secret().map_err(fail)?;

        prop_assert!(loaded.is_none());
        prop_assert_eq!(desk.read_planted(SecretKind::PeerSecret)?, None);
    }
}
