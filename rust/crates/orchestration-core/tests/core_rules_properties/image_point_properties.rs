use proptest::prelude::*;

use crate::core_rules_properties::image_variants::dimensions;

const MOST_SHOWN_POINTS: u32 = 50_000_000;
const WIDEST_SIDE: u32 = 100_000;

proptest! {
    #[test]
    fn test_has_too_many_points_property_starts_above_the_limit(
        width in 1..=WIDEST_SIDE,
        further_rows in 1..=u32::MAX / 2,
    ) {
        let most_rows = MOST_SHOWN_POINTS / width;
        let shown = dimensions(width, most_rows);
        let hidden = dimensions(width, most_rows + further_rows);

        prop_assert!(!shown.has_too_many_points());
        prop_assert!(hidden.has_too_many_points());
    }
}
