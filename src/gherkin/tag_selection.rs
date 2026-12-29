use crate::feature_model::{Feature, Scenario};

#[must_use]
pub fn select_tagged_scenarios<'feature>(
    feature: &'feature Feature,
    tag: &str,
) -> Vec<&'feature Scenario> {
    let mut tagged_scenarios = Vec::new();
    for rule in &feature.rules {
        for scenario in &rule.scenarios {
            let carries_tag =
                scenario.tags.iter().any(|scenario_tag| scenario_tag == tag);
            if carries_tag {
                tagged_scenarios.push(scenario);
            }
        }
    }
    tagged_scenarios
}
