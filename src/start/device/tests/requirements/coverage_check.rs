use orchestration_requirements::feature_model::{Feature, Rule, Scenario};
use orchestration_requirements::requirement_files::{
    RequirementLoadError, load_requirement_feature,
    read_requirement_file_names,
};

use crate::support::requirements::bound_features::{
    BOUND_FEATURE_TAGS, BOUND_RULES, is_run_elsewhere,
};

const RUST_OWNED_TAGS: [&str; 6] = [
    "@server",
    "@runner",
    "@cli",
    "@link",
    "@doorkeeper",
    "@guard",
];

fn is_owned_by_rust(scenario: &Scenario) -> bool {
    let tags = &scenario.tags;
    tags.iter()
        .any(|tag| RUST_OWNED_TAGS.contains(&tag.as_str()))
}

fn is_run_by_a_binding(
    file_name: &str,
    rule: &Rule,
    scenario: &Scenario,
) -> bool {
    if !is_run_elsewhere(file_name, &rule.name) {
        return carries_a_bound_tag(file_name, scenario);
    }
    BOUND_RULES.iter().any(|(runner_file, file, rule_name)| {
        *file == file_name
            && *rule_name == rule.name
            && carries_a_bound_tag(runner_file, scenario)
    })
}

fn carries_a_bound_tag(file_name: &str, scenario: &Scenario) -> bool {
    let tags = &scenario.tags;
    tags.iter()
        .any(|tag| BOUND_FEATURE_TAGS.contains(&(file_name, tag.as_str())))
}

fn list_unbound_scenarios(file_name: &str, feature: &Feature) -> Vec<String> {
    let mut unbound_scenarios = Vec::new();
    for rule in &feature.rules {
        for scenario in &rule.scenarios {
            let is_unbound = is_owned_by_rust(scenario)
                && !is_run_by_a_binding(file_name, rule, scenario);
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
        let feature = load_requirement_feature(&file_name)?;
        unbound_scenarios.extend(list_unbound_scenarios(&file_name, &feature));
    }

    assert!(
        unbound_scenarios.is_empty(),
        "no binding runs these scenarios: {unbound_scenarios:#?}"
    );
    Ok(())
}
