use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;

use proptest::prelude::*;

use crate::add_project::device::command_handler_properties::git_desk::{
    GIT_CASES, folder_name_strategy, guard_committed, read_git_problem,
};
use crate::support::property_failure::fail;

const LOCKED_FOLDER_MODE: u32 = 0o000;
const OPEN_FOLDER_MODE: u32 = 0o755;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GIT_CASES))]

    #[test]
    fn test_start_git_property_names_a_folder_it_may_not_enter(
        name in folder_name_strategy(),
    ) {
        let guarded = guard_committed(&name)?;
        let folder = &guarded.chosen;
        let locked = Permissions::from_mode(LOCKED_FOLDER_MODE);
        fs::set_permissions(folder, locked).map_err(fail)?;

        let problem = read_git_problem(folder);

        let opened = Permissions::from_mode(OPEN_FOLDER_MODE);
        fs::set_permissions(folder, opened).map_err(fail)?;
        let folder_path = folder.display().to_string();
        prop_assert!(problem.contains(&folder_path), "{}", problem);
    }
}
