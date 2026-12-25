use orchestration_requirements::requirement_files::load_requirement_feature;
use orchestration_requirements::scenario_running::run_scenario;
use proptest::prelude::*;

use crate::approvals_steps::{APPROVALS_FEATURE, list_approval_steps};
use crate::approvals_world::ApprovalsWorld;
use crate::communication_properties::MACHINE_PATTERN;
use crate::fleet_text::describe;
use crate::scenario_variation::{distinct_values, vary_named_scenario};

const PROPERTY_CASES: u32 = 1;
const TITLE_PATTERN: &str = "[A-Z][a-z]{3,8} [a-z]{3,8}";
const COMMAND_PATTERN: &str = "rm -rf [a-z]{4,9}";
const BRANCH_PATTERN: &str = "[a-z]{4,9}";
const ONE_TITLE: &[&str] = &[TITLE_PATTERN];
const TITLE_AND_COMMAND: &[&str] = &[TITLE_PATTERN, COMMAND_PATTERN];
const TWO_TITLES_AND_COMMAND: &[&str] =
    &[TITLE_PATTERN, TITLE_PATTERN, COMMAND_PATTERN];
const TWO_MACHINES_TITLE_AND_BRANCH: &[&str] = &[
    MACHINE_PATTERN,
    MACHINE_PATTERN,
    TITLE_PATTERN,
    BRANCH_PATTERN,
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
    fn test_approve_property_runs_the_command(
        replacements in distinct_values(TITLE_AND_COMMAND),
    ) {
        let outcome = run_varied_scenario(
            "Approving lets the agent go on",
            &["Fix login", "rm -rf build"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_deny_property_stops_only_the_command(
        replacements in distinct_values(TITLE_AND_COMMAND),
    ) {
        let outcome = run_varied_scenario(
            "Denying stops the action but not the agent",
            &["Fix login", "rm -rf build"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_approve_on_client_property_shows_on_every_client(
        replacements in distinct_values(TWO_MACHINES_TITLE_AND_BRANCH),
    ) {
        let outcome = run_varied_scenario(
            "Any client of the user can decide",
            &["laptop", "phone", "Fix login", "main"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_try_to_approve_property_refuses_finished_runs(
        replacements in distinct_values(ONE_TITLE),
    ) {
        let outcome = run_varied_scenario(
            "An approval of a finished run can no longer be decided",
            &["Fix login"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_run_command_property_never_asks_when_set(
        replacements in distinct_values(TITLE_AND_COMMAND),
    ) {
        let outcome = run_varied_scenario(
            "The agent of a never-ask task runs commands without asking",
            &["Fix login", "rm -rf build"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_set_to_ask_property_holds_for_its_own_task(
        replacements in distinct_values(TWO_TITLES_AND_COMMAND),
    ) {
        let outcome = run_varied_scenario(
            "The setting holds for its own task only",
            &["Fix login", "Write docs", "rm -rf build"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_set_workspace_to_ask_property_yields_to_the_task(
        replacements in distinct_values(TITLE_AND_COMMAND),
    ) {
        let outcome = run_varied_scenario(
            "The task's setting wins over its workspace's",
            &["Fix login", "rm -rf build"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_tell_agon_to_never_ask_property_saves_the_setting(
        replacements in distinct_values(ONE_TITLE),
    ) {
        let outcome = run_varied_scenario(
            "The user sets through Agon whether a task asks",
            &["Fix login"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_push_by_itself_property_never_asks_when_set(
        title in TITLE_PATTERN,
    ) {
        let branch = name_branch_after(&title);
        let outcome = run_varied_scenario(
            "The agent of a never-ask task pushes without asking",
            &["Fix login", "fix-login"],
            &[title, branch],
        );
        prop_assert_eq!(outcome, Ok(()));
    }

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
