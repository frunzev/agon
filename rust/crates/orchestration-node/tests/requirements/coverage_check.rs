use orchestration_requirements::feature_model::{Feature, Scenario};
use orchestration_requirements::requirement_files::{
    RequirementLoadError, load_requirement_feature,
    read_requirement_file_names,
};

use crate::bound_features::{
    BOUND_FEATURE_TAGS, NOT_YET_BOUND_FEATURES, NOT_YET_BUILT_SCENARIOS,
    is_scenario_built,
};

const RUST_OWNED_TAGS: [&str; 3] = ["@server", "@runner", "@cli"];

fn is_owned_by_rust(scenario: &Scenario) -> bool {
    let tags = &scenario.tags;
    tags.iter()
        .any(|tag| RUST_OWNED_TAGS.contains(&tag.as_str()))
}

fn is_run_by_a_binding(file_name: &str, scenario: &Scenario) -> bool {
    let tags = &scenario.tags;
    tags.iter()
        .any(|tag| BOUND_FEATURE_TAGS.contains(&(file_name, tag.as_str())))
}

fn list_unbound_scenarios(file_name: &str, feature: &Feature) -> Vec<String> {
    let mut unbound_scenarios = Vec::new();
    for rule in &feature.rules {
        for scenario in &rule.scenarios {
            let is_unbound = is_scenario_built(file_name, &scenario.name)
                && is_owned_by_rust(scenario)
                && !is_run_by_a_binding(file_name, scenario);
            if is_unbound {
                unbound_scenarios
                    .push(format!("{file_name}: {}", scenario.name));
            }
        }
    }
    unbound_scenarios
}

#[test]
fn every_requirement_feature_file_parses() -> Result<(), RequirementLoadError>
{
    let file_names = read_requirement_file_names()?;

    assert_ne!(file_names.len(), 0, "requirements/ holds no feature file");
    for file_name in file_names {
        load_requirement_feature(&file_name)?;
    }
    Ok(())
}

#[test]
fn every_rust_owned_scenario_is_run_by_a_binding()
-> Result<(), RequirementLoadError> {
    let mut unbound_scenarios = Vec::new();
    for file_name in read_requirement_file_names()? {
        if NOT_YET_BOUND_FEATURES.contains(&file_name.as_str()) {
            continue;
        }
        let feature = load_requirement_feature(&file_name)?;
        unbound_scenarios.extend(list_unbound_scenarios(&file_name, &feature));
    }

    assert!(
        unbound_scenarios.is_empty(),
        "no binding runs these scenarios: {unbound_scenarios:#?}"
    );
    Ok(())
}

#[test]
fn no_bound_feature_is_listed_as_not_yet_bound() {
    for (file_name, tag) in BOUND_FEATURE_TAGS {
        let is_listed = NOT_YET_BOUND_FEATURES.contains(file_name);
        assert!(!is_listed, "{file_name} runs {tag} yet is not yet bound");
    }
}

#[test]
fn every_not_yet_built_scenario_names_a_scenario()
-> Result<(), RequirementLoadError> {
    for (file_name, scenario_name) in NOT_YET_BUILT_SCENARIOS {
        let feature = load_requirement_feature(file_name)?;
        let is_named = feature
            .rules
            .iter()
            .flat_map(|rule| &rule.scenarios)
            .any(|scenario| scenario.name == *scenario_name);
        assert!(is_named, "{file_name} has no scenario {scenario_name}");
    }
    Ok(())
}
