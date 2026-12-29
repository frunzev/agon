use proptest::prelude::{any, prop_assert_eq, proptest};
use proptest::sample::select;

use crate::layout::{NEEDED_ENTRIES, TEST_FOLDER, find_wrong_entries};

proptest! {
    #[test]
    fn test_find_wrong_entries_property_a_module_has_exactly_its_parts(
        has_tests in any::<bool>(),
        missing in select(NEEDED_ENTRIES.to_vec()),
        loose in "[a-z]{1,8}_[a-z]{1,8}",
    ) {
        let tests: &[&str] = if has_tests { &[TEST_FOLDER] } else { &[] };
        let entries = [&NEEDED_ENTRIES[..], tests].concat();
        let too_many = [&entries[..], &[loose.as_str()]].concat();
        let too_few: Vec<&str> = entries
            .iter()
            .copied()
            .filter(|entry| *entry != missing)
            .collect();

        prop_assert_eq!(find_wrong_entries(&entries), Vec::<String>::new());
        prop_assert_eq!(find_wrong_entries(&too_many), vec![loose]);
        prop_assert_eq!(
            find_wrong_entries(&too_few),
            vec![format!("no {missing}")]
        );
    }
}
