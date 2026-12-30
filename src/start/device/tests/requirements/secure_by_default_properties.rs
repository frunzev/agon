use std::collections::BTreeMap;

use orchestration_requirements::literal_variation::vary_scenario_literals;
use orchestration_requirements::scenario_running::run_scenario;
use proptest::prelude::*;

use crate::secure_by_default_steps::{list_secure_steps, load_secure_feature};
use crate::support::error_description::describe;
use crate::support::requirements::communication_properties::{
    MACHINE_PATTERN, PROPERTY_CASES,
};
use crate::support::requirements::scenario_variation::find_named_scenario;
use crate::support::requirements::secure_world::SecureWorld;

fn run_varied_scenario(
    scenario_name: &str,
    replacements: &BTreeMap<String, String>,
    world: SecureWorld,
) -> Result<(), String> {
    let feature = load_secure_feature()?;
    let scenario = find_named_scenario(feature, scenario_name)?;
    let varied =
        vary_scenario_literals(&scenario, replacements).map_err(describe)?;
    let mut world = world;
    run_scenario(&varied, &list_secure_steps(), &mut world).map_err(describe)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROPERTY_CASES))]

    #[test]
    fn test_pair_machine_property_any_chip_machine_keeps_its_key(
        name in MACHINE_PATTERN,
    ) {
        let replacements = BTreeMap::from([("office-pc".to_owned(), name)]);
        let outcome = run_varied_scenario(
            "The app creates and keeps every key by itself",
            &replacements,
            SecureWorld::default(),
        );
        prop_assert_eq!(outcome, Ok(()));
    }
}
