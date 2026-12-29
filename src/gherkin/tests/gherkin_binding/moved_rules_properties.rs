use orchestration_requirements::feature_model::Rule;
use orchestration_requirements::moved_rules::{
    MovedRule, load_feature_with_moved_rules,
};
use orchestration_requirements::requirement_files::{
    load_requirement_feature, read_requirement_file_names,
};
use proptest::prelude::*;
use proptest::sample::{Index, subsequence};

proptest! {
    #[test]
    fn test_load_feature_with_moved_rules_property_adds_only_its_own(
        runner in any::<Index>(),
        source in any::<Index>(),
        other in any::<Index>(),
        chosen in subsequence((0..40).collect::<Vec<usize>>(), 0..=40),
    ) {
        let file_names = read_requirement_file_names()?;
        let runner_file = runner.get(&file_names);
        let file = source.get(&file_names);
        let other_file = other.get(&file_names);
        prop_assume!(runner_file != other_file);
        let own_rules = load_requirement_feature(runner_file)?.rules;
        let source_rules = load_requirement_feature(file)?.rules;
        let moving: Vec<Rule> = chosen
            .iter()
            .filter_map(|place| source_rules.get(*place).cloned())
            .collect();
        let move_to = |runner_file| {
            moving.iter().map(move |rule| MovedRule {
                runner_file,
                file,
                rule: &rule.name,
            })
        };
        let moved_rules: Vec<MovedRule> =
            move_to(other_file).chain(move_to(runner_file)).collect();

        let loaded =
            load_feature_with_moved_rules(runner_file, &moved_rules)?;

        prop_assert_eq!(loaded.rules, [own_rules, moving].concat());
    }
}
