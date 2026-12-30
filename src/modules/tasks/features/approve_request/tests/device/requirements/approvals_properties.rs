use orchestration_requirements::scenario_running::run_scenario;
use proptest::prelude::*;
use proptest::sample::select;

use crate::approve_request::device::requirements::approvals_steps::list_approval_steps;
use crate::support::error_description::describe;
use crate::support::requirements::approvals_world::ApprovalsWorld;
use crate::support::requirements::bound_features::{
    APPROVALS_FEATURE, load_bound_rules,
};
use crate::support::requirements::communication_properties::MACHINE_PATTERN;
use crate::support::requirements::scenario_variation::vary_named_scenario;

const PROPERTY_CASES: u32 = 1;
const TITLE_PATTERN: &str = "[A-Z][a-z]{3,8} [a-z]{3,8}";
const OUTSIDE_ACTIONS: &[&str] = &[
    "approve a push of",
    "cancel the run of",
    "retry the run of",
    "write to the agent of",
];
const ENDING_EVENTS: &[&str] = &[
    "the user stops the work and starts it again",
    "the user stops the work and writes \"Go on\"",
    "the computer of the agent stops and starts again",
];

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
    let feature = load_bound_rules(APPROVALS_FEATURE)?;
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
    fn test_require_run_access_property_an_outside_client_changes_nothing(
        title in TITLE_PATTERN,
        client_name in MACHINE_PATTERN,
        action in select(OUTSIDE_ACTIONS),
    ) {
        let attempt = format!("{action} \"Fix login\"");
        let scenario_name =
            format!("A client outside the workspace is refused ({attempt})");
        let outcome = run_varied_scenario(
            &scenario_name,
            &["Fix login", "guest-laptop"],
            &[title, client_name],
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_verify_trusted_decision_property_an_outside_client_cannot_approve(
        title in TITLE_PATTERN,
    ) {
        let outcome = run_varied_scenario(
            "A runner accepts only approvals from its workspace",
            &["Fix login"],
            &[title],
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_withdraw_forsaken_requests_property_nobody_asks_after_the_end(
        title in TITLE_PATTERN,
        event in select(ENDING_EVENTS),
    ) {
        let scenario_name = format!(
            "The request of an ended agent never opens again ({event})"
        );
        let outcome =
            run_varied_scenario(&scenario_name, &["Fix login"], &[title]);
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_describe_push_property_names_the_folder(title in TITLE_PATTERN) {
        let outcome = run_varied_push_place(
            &title,
            "a folder ~/projects/api",
            "api",
        );
        prop_assert_eq!(outcome, Ok(()));
    }
}
