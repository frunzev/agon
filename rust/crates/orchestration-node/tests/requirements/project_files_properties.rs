use orchestration_requirements::scenario_running::run_scenario;
use proptest::prelude::*;

use crate::communication_properties::{MACHINE_PATTERN, PROPERTY_CASES};
use crate::fleet_text::describe;
use crate::project_files_steps::{
    list_project_files_steps, load_project_files_feature,
};
use crate::project_files_world::ProjectFilesWorld;
use crate::scenario_variation::{distinct_values, vary_named_scenario};

const NAME_PATTERN: &str = "[a-z]{3,8}";
const FOLDER_PATTERN: &str = "~/[a-z]{3,8}/[a-z]{3,8}( [a-z]{3,8})?";
const FILE_PATTERN: &str = "[a-z]{3,8}\\.md";
const NO_SHRINKING: u32 = 0;
const NAME_AND_FOLDER: &[&str] = &[NAME_PATTERN, FOLDER_PATTERN];
const NAME_FOLDER_AND_FILE: &[&str] =
    &[NAME_PATTERN, FOLDER_PATTERN, FILE_PATTERN];
const NAME_FOLDER_AND_MACHINES: &[&str] = &[
    NAME_PATTERN,
    FOLDER_PATTERN,
    MACHINE_PATTERN,
    MACHINE_PATTERN,
];

pub fn run_varied(
    scenario_name: &str,
    literals: &[&str],
    replacements: &[String],
) -> Result<(), String> {
    let feature = load_project_files_feature()?;
    let scenario =
        vary_named_scenario(feature, scenario_name, literals, replacements)?;
    let mut world = ProjectFilesWorld::default();
    let steps = list_project_files_steps();
    run_scenario(&scenario, &steps, &mut world).map_err(describe)
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: PROPERTY_CASES,
        max_shrink_iters: NO_SHRINKING,
        ..ProptestConfig::default()
    })]

    #[test]
    fn test_open_files_on_this_computer_property_needs_no_task(
        names in distinct_values(NAME_AND_FOLDER),
    ) {
        let outcome = run_varied(
            "A folder on this computer opens before any task has run",
            &["api", "~/projects/api"],
            &names,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_open_files_on_this_computer_property_shows_any_new_commit(
        names in distinct_values(NAME_FOLDER_AND_FILE),
    ) {
        let outcome = run_varied(
            "New commits in the folder show without a new task",
            &["api", "~/projects/api", "notes.md"],
            &names,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_open_files_from_client_property_lists_any_paired_folder(
        names in distinct_values(NAME_FOLDER_AND_MACHINES),
    ) {
        let outcome = run_varied(
            "Another paired client opens the folder through this computer",
            &["api", "~/projects/api", "office-pc", "laptop"],
            &names,
        );
        prop_assert_eq!(outcome, Ok(()));
    }
}
