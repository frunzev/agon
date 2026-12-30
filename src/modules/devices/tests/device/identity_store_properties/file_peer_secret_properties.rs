use std::fs;

use agon_modules::devices::{IdentityStore, PEER_SECRET_LENGTH};
use agon_shared::encryption::IDENTITY_SECRET_LENGTH;
use proptest::collection::vec;
use proptest::prelude::*;

use crate::device::identity_store_properties::save_and_load_contract::{
    check_peer_secret_load_is_damaged, check_peer_secret_loads_as,
    check_peer_secret_round_trip, check_saving_one_secret_keeps_the_others,
};
use crate::device::identity_store_properties::store_contract::full_snapshot_strategy;
use crate::device::identity_store_properties::store_desk::{
    STORE_CASE_COUNT, SecretKind, open_file_desk, peer_secret_strategy,
    wrong_length_strategy,
};
use crate::support::case_folders::list_file_names;
use crate::support::property_failure::fail;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(STORE_CASE_COUNT))]

    #[test]
    fn test_file_identity_store_save_peer_secret_property_load_returns_it(
        peer_secret in peer_secret_strategy(),
    ) {
        let desk = open_file_desk()?;

        check_peer_secret_round_trip(&desk.store, &peer_secret)?;
    }

    #[test]
    fn test_file_identity_store_save_peer_secret_property_last_save_wins(
        first_secret in peer_secret_strategy(),
        second_secret in peer_secret_strategy(),
    ) {
        let desk = open_file_desk()?;

        desk.store.save_peer_secret(&first_secret).map_err(fail)?;
        desk.store.save_peer_secret(&second_secret).map_err(fail)?;

        let stored = fs::read(desk.path_of(SecretKind::PeerSecret))
            .map_err(fail)?;
        prop_assert_eq!(stored, second_secret.to_vec());
    }

    #[test]
    fn test_file_identity_store_save_peer_secret_property_keeps_others(
        secrets in full_snapshot_strategy(),
        peer_secret in peer_secret_strategy(),
    ) {
        let desk = open_file_desk()?;

        check_saving_one_secret_keeps_the_others(
            &desk.store,
            &secrets,
            SecretKind::PeerSecret,
            &peer_secret,
        )?;
    }

    #[test]
    fn test_file_identity_store_load_peer_secret_property_reads_planted(
        planted in peer_secret_strategy(),
    ) {
        let desk = open_file_desk()?;
        desk.plant(SecretKind::PeerSecret, &planted)?;

        check_peer_secret_loads_as(&desk.store, &planted)?;
    }

    #[test]
    fn test_file_identity_store_load_peer_secret_property_wrong_size_damaged(
        planted in wrong_length_strategy(PEER_SECRET_LENGTH),
    ) {
        let desk = open_file_desk()?;
        desk.plant(SecretKind::PeerSecret, &planted)?;

        check_peer_secret_load_is_damaged(&desk.store)?;

        let still_stored =
            fs::read(desk.path_of(SecretKind::PeerSecret)).map_err(fail)?;
        prop_assert_eq!(still_stored, planted);
    }

    #[test]
    fn test_file_identity_store_load_peer_secret_property_absent_is_none(
        identity_secret in vec(any::<u8>(), IDENTITY_SECRET_LENGTH),
    ) {
        let desk = open_file_desk()?;
        desk.plant(SecretKind::Identity, &identity_secret)?;

        let loaded = desk.store.load_peer_secret().map_err(fail)?;

        prop_assert!(loaded.is_none());
        let names = list_file_names(desk.folder.path())?;
        prop_assert_eq!(names, vec![SecretKind::Identity.file_name()]);
    }
}
