use std::collections::BTreeSet;
use std::path::Path;

use agon_modules::projects::{
    cached_clone_folder, encode_clone_folder_name, record_clone_address,
};
use proptest::collection::btree_set;
use proptest::prelude::*;

use crate::device::process_and_cover_properties::clone_name_support::{
    any_address, any_long_address,
};
use crate::device::sandbox_and_screen_properties::recorded_clones::{
    is_shortened, list_or_fail, make_clone, record,
};
use crate::support::process_and_cover_properties::target_folders::create_target_folder;

const SHORT_ADDRESS_PATTERN: &str =
    "[a-z0-9-]{1,8}\\.[a-z]{2,3}/[a-z]{1,8}/[a-z]{1,8}";
const LISTING_CASES: u32 = 6;

fn make_recorded_clone(
    cache_root: &Path,
    address: &str,
) -> Result<(), TestCaseError> {
    let folder = make_clone(cache_root, address)?;
    record(&folder, address)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(LISTING_CASES))]

    #[test]
    fn test_list_cached_repositories_property_lists_long_recorded_addresses(
        addresses in btree_set(any_long_address(), 1..4),
    ) {
        let cache = create_target_folder()?;
        for address in &addresses {
            make_recorded_clone(cache.path(), address)?;
        }

        let listed = list_or_fail(cache.path())?;

        let expected: Vec<String> = addresses.into_iter().collect();
        prop_assert_eq!(listed, expected);
    }

    #[test]
    fn test_list_cached_repositories_property_plain_names_need_no_record(
        recorded in btree_set(SHORT_ADDRESS_PATTERN, 0..3),
        unrecorded in btree_set(SHORT_ADDRESS_PATTERN, 0..3),
    ) {
        let cache = create_target_folder()?;
        for address in &recorded {
            make_recorded_clone(cache.path(), address)?;
        }
        for address in unrecorded.difference(&recorded) {
            make_clone(cache.path(), address)?;
        }

        let listed = list_or_fail(cache.path())?;

        let expected: BTreeSet<String> =
            recorded.union(&unrecorded).cloned().collect();
        let expected: Vec<String> = expected.into_iter().collect();
        prop_assert_eq!(listed, expected);
    }

    #[test]
    fn test_list_cached_repositories_property_ignores_foreign_records(
        address in any_long_address(),
        foreign_address in any_address(),
    ) {
        prop_assume!(is_shortened(&address));
        prop_assume!(
            encode_clone_folder_name(&foreign_address)
                != encode_clone_folder_name(&address)
        );
        let cache = create_target_folder()?;
        let folder = make_clone(cache.path(), &address)?;
        record(&folder, &foreign_address)?;

        let listed = list_or_fail(cache.path())?;

        prop_assert_eq!(listed, Vec::<String>::new());
    }

    #[test]
    fn test_record_clone_address_property_any_address_reads_back(
        address in any_address(),
    ) {
        prop_assume!(!address.is_empty());
        let cache = create_target_folder()?;
        make_recorded_clone(cache.path(), &address)?;

        prop_assert_eq!(list_or_fail(cache.path())?, vec![address]);
    }

    #[test]
    fn test_record_clone_address_property_recording_again_changes_nothing(
        address in any_address(),
        times in 1_usize..4,
    ) {
        prop_assume!(!address.is_empty());
        let cache = create_target_folder()?;
        let folder = make_clone(cache.path(), &address)?;
        for _ in 0..times {
            record(&folder, &address)?;
        }

        prop_assert_eq!(list_or_fail(cache.path())?, vec![address]);
    }

    #[test]
    fn test_record_clone_address_property_missing_clone_folder_fails(
        address in any_address(),
    ) {
        prop_assume!(!address.is_empty());
        let cache = create_target_folder()?;
        let folder = cached_clone_folder(cache.path(), &address);

        let recorded = record_clone_address(&folder, &address);

        prop_assert!(recorded.is_err());
        prop_assert_eq!(list_or_fail(cache.path())?, Vec::<String>::new());
    }
}
