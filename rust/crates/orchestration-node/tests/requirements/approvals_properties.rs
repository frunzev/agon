use orchestration_requirements::requirement_files::load_requirement_feature;
use orchestration_requirements::scenario_running::run_scenario;
use proptest::prelude::*;

use crate::approvals_steps::{APPROVALS_FEATURE, list_approval_steps};
use crate::approvals_world::ApprovalsWorld;
use crate::fleet_text::describe;
use crate::scenario_variation::vary_named_scenario;

const PROPERTY_CASES: u32 = 1;
const TITLE_PATTERN: &str = "[A-Z][a-z]{3,8} [a-z]{3,8}";

fn name_branch_after(title: &str) -> String {
    title.to_lowercase().replace(' ', "-")
}

fn run_varied_push_place(
    title: &str,
    repository: &str,
    place: &str,
) -> Result<(), String> {
    let branch = name_branch_after(title);
    let scenario_name =
        format!("A finished push says where it went ({repository}, {place})");
    let old_text = format!("Pushed 1 commit to fix-login in {place}");
    let new_text = format!("Pushed 1 commit to {branch} in {place}");
    run_varied_scenario(
        &scenario_name,
        &["Fix login", "fix-login", &old_text],
        &[title.to_owned(), branch, new_text],
    )
}

fn run_varied_scenario(
    scenario_name: &str,
    literals: &[&str],
    replacements: &[String],
) -> Result<(), String> {
    let feature =
        load_requirement_feature(APPROVALS_FEATURE).map_err(describe)?;
    let varied =
        vary_named_scenario(feature, scenario_name, literals, replacements)?;
    let mut world = ApprovalsWorld::default();
    run_scenario(&varied, &list_approval_steps(), &mut world).map_err(describe)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROPERTY_CASES))]
    #[test]
    fn test_describe_push_property_names_the_hosted_repository(
        title in TITLE_PATTERN,
    ) {
        let outcome = run_varied_push_place(
            &title,
            "github.com/acme/api",
            "github.com/acme/api",
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_describe_push_property_names_the_folder(title in TITLE_PATTERN) {
        let outcome = run_varied_push_place(
            &title,
            "a folder ~/projects/api",
            "~/projects/api on this computer",
        );
        prop_assert_eq!(outcome, Ok(()));
    }
}
