use orchestration_requirements::tag_selection::select_tagged_scenarios;
use proptest::prelude::*;

use crate::feature_strategies::{TAG_PATTERN, every_scenario, feature};

proptest! {
    #[test]
    fn test_select_tagged_scenarios_property_returns_only_tagged_ones(
        generated_feature in feature(),
        tag in TAG_PATTERN,
    ) {
        let selected = select_tagged_scenarios(&generated_feature, &tag);

        for scenario in &selected {
            prop_assert!(scenario.tags.contains(&tag));
        }
    }

    #[test]
    fn test_select_tagged_scenarios_property_misses_no_tagged_one_in_order(
        generated_feature in feature(),
        tag in TAG_PATTERN,
    ) {
        let selected = select_tagged_scenarios(&generated_feature, &tag);

        let mut expected = Vec::new();
        for scenario in every_scenario(&generated_feature) {
            if scenario.tags.contains(&tag) {
                expected.push(scenario);
            }
        }
        prop_assert_eq!(selected, expected);
    }

    #[test]
    fn test_select_tagged_scenarios_property_a_shared_tag_selects_all(
        generated_feature in feature(),
    ) {
        let mut tagged_feature = generated_feature.clone();
        for rule in &mut tagged_feature.rules {
            for scenario in &mut rule.scenarios {
                scenario.tags.push("@everywhere".to_owned());
            }
        }

        let selected = select_tagged_scenarios(&tagged_feature, "@everywhere");

        prop_assert_eq!(selected, every_scenario(&tagged_feature));
    }
}
