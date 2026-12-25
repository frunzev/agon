use std::collections::BTreeMap;

use orchestration_requirements::literal_variation::vary_scenario_literals;
use orchestration_requirements::scenario_running::run_scenario;
use proptest::prelude::*;

use crate::communication_properties::{
    MACHINE_PATTERN, PROPERTY_CASES, TITLE_PATTERN,
};
use crate::fleet_text::describe;
use crate::scenario_variation::find_named_scenario;
use crate::secure_by_default_steps::{list_secure_steps, load_secure_feature};
use crate::secure_world::SecureWorld;

const CLASSIC_TOKEN_PATTERN: &str = "gh[pousr]_[A-Za-z0-9]{36}";
const FINE_GRAINED_TOKEN_PATTERN: &str =
    "github_pat_[A-Za-z0-9]{22}_[A-Za-z0-9]{59}";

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

fn github_token() -> impl Strategy<Value = String> {
    prop_oneof![CLASSIC_TOKEN_PATTERN, FINE_GRAINED_TOKEN_PATTERN]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROPERTY_CASES))]

    #[test]
    fn test_hide_secrets_scenario_property_any_github_token_is_hidden(
        title in TITLE_PATTERN,
        token in github_token(),
    ) {
        let replacements = BTreeMap::from([("Fix login".to_owned(), title)]);
        let world = SecureWorld::printing_github_token(token);
        let outcome = run_varied_scenario(
            "Secrets in agent logs are hidden by themselves",
            &replacements,
            world,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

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

    #[test]
    fn test_start_run_property_any_run_token_ends_with_its_run(
        name in MACHINE_PATTERN,
        title in TITLE_PATTERN,
    ) {
        let replacements = BTreeMap::from([
            ("office-pc".to_owned(), name),
            ("Fix login".to_owned(), title),
        ]);
        let outcome = run_varied_scenario(
            "Each run gets a short-lived token by itself",
            &replacements,
            SecureWorld::default(),
        );
        prop_assert_eq!(outcome, Ok(()));
    }
}
