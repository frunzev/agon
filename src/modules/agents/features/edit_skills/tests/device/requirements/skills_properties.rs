use orchestration_requirements::requirement_files::load_requirement_feature;
use orchestration_requirements::scenario_running::run_scenario;
use proptest::prelude::*;

use crate::edit_skills::device::requirements::skills_steps::list_skill_steps;
use crate::edit_skills::device::requirements::skills_world::SkillsWorld;
use crate::support::error_description::describe;
use crate::support::requirements::bound_features::SKILLS_FEATURE;
use crate::support::requirements::scenario_variation::{
    distinct_values, vary_named_scenario,
};

const PROPERTY_CASES: u32 = 1;
const NAME_PATTERN: &str = "[a-z]{4,9}-[a-z]{4,9}";
const ONE_NAME: &[&str] = &[NAME_PATTERN];
const TWO_NAMES: &[&str] = &[NAME_PATTERN, NAME_PATTERN];
const THREE_NAMES: &[&str] = &[NAME_PATTERN, NAME_PATTERN, NAME_PATTERN];

fn run_varied_scenario(
    scenario_name: &str,
    literals: &[&str],
    replacements: &[String],
) -> Result<(), String> {
    let feature =
        load_requirement_feature(SKILLS_FEATURE).map_err(describe)?;
    let varied =
        vary_named_scenario(feature, scenario_name, literals, replacements)?;
    let mut world = SkillsWorld::default();
    run_scenario(&varied, &list_skill_steps(), &mut world).map_err(describe)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROPERTY_CASES))]
    #[test]
    fn test_create_skill_property_keeps_its_instructions(
        replacements in distinct_values(ONE_NAME),
    ) {
        let outcome = run_varied_scenario(
            "A created skill is saved with its instructions",
            &["release-ios-app"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_create_skill_property_applies_everywhere(
        replacements in distinct_values(TWO_NAMES),
    ) {
        let outcome = run_varied_scenario(
            "A created skill applies to every workspace and project",
            &["release-ios-app", "personal"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_create_skill_property_reaches_runners_of_one_workspace(
        replacements in distinct_values(TWO_NAMES),
    ) {
        let outcome = run_varied_scenario(
            "A created skill reaches a runner of another workspace",
            &["release-ios-app", "personal"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_create_workspace_property_shares_earlier_skills(
        replacements in distinct_values(TWO_NAMES),
    ) {
        let outcome = run_varied_scenario(
            "A created skill reaches a workspace made after it",
            &["release-ios-app", "personal"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_create_limited_skill_property_leaves_out_other_projects(
        replacements in distinct_values(THREE_NAMES),
    ) {
        let outcome = run_varied_scenario(
            "A skill limited to one project applies only there",
            &["release-ios-app", "docs", "api"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_delete_project_property_the_skill_stays_in_the_list(
        replacements in distinct_values(THREE_NAMES),
    ) {
        let outcome = run_varied_scenario(
            "A skill stays in the list when its last project is deleted",
            &["release-ios-app", "docs", "api"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_limit_skill_property_a_skill_without_a_project_gets_one(
        replacements in distinct_values(THREE_NAMES),
    ) {
        let outcome = run_varied_scenario(
            "A skill without a project is limited to another one",
            &["release-ios-app", "docs", "api"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_allow_improving_property_saves_at_once(
        replacements in distinct_values(ONE_NAME),
    ) {
        let outcome = run_varied_scenario(
            "An improvement to an automatic skill is saved at once",
            &["release-ios-app"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_allow_improving_after_asking_property_waits(
        replacements in distinct_values(ONE_NAME),
    ) {
        let outcome = run_varied_scenario(
            "An improvement to an ask-first skill waits for approval",
            &["release-ios-app"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_deny_change_property_keeps_the_skill(
        replacements in distinct_values(ONE_NAME),
    ) {
        let outcome = run_varied_scenario(
            "Denying an improvement changes nothing",
            &["release-ios-app"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_forbid_improving_property_keeps_the_skill(
        replacements in distinct_values(ONE_NAME),
    ) {
        let outcome = run_varied_scenario(
            "An improvement to a skill that forbids it is refused",
            &["release-ios-app"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_ask_first_through_agon_property_saves_the_setting(
        replacements in distinct_values(ONE_NAME),
    ) {
        let outcome = run_varied_scenario(
            "The user sets through Agon who may improve a skill",
            &["release-ios-app"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }
}
