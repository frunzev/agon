use std::fs;

use proptest::prelude::*;
use serde_json::{Value, json};

use crate::device::library_and_project_command_properties::folder_desk::{
    FOLDER_CASES, create_temporary_folder, folder_name_strategy,
};
use crate::support::free_port::pick_free_port;
use crate::support::git_origin::run_git;
use crate::support::hosting_properties::hosting_desk::hosting_configuration;
use crate::support::hosting_steps::build_hosted_account_command;
use crate::support::node_process::{NodeProcess, ProcessSetup};
use crate::support::prepared_workspace_checks::check_on_prepared_workspace;
use crate::support::property_failure::fail;
use crate::support::server_hosting_backup_properties::folder_locks::{
    OPEN_FOLDER_MODE, READ_ONLY_FOLDER_MODE, set_folder_mode,
};

const COMMIT_CASES: u32 = 1;
const GLOBAL_SETTINGS_VARIABLE: &str = "GIT_CONFIG_GLOBAL";
const NO_SYSTEM_SETTINGS_VARIABLE: &str = "GIT_CONFIG_NOSYSTEM";
const EMPTY_SETTINGS_FILE: &str = "empty-git-settings";
const DATA_FOLDER_NAME: &str = "node-data";
const FALLBACK_AUTHOR: &str = "Agon <agon@agents-orchestration.invalid>";

fn build_creation_command(parent: &str, name: &str) -> Value {
    json!({
        "command": "create_local_folder",
        "parent": parent,
        "name": name,
    })
}

#[test]
fn test_create_local_folder_property_a_locked_parent_stays_untouched() {
    check_on_prepared_workspace(
        FOLDER_CASES,
        &folder_name_strategy(),
        |prepared, folder_name| {
            let parent = create_temporary_folder().map_err(fail)?;
            let parent_text = parent.path().display().to_string();
            set_folder_mode(parent.path(), READ_ONLY_FOLDER_MODE)
                .map_err(fail)?;

            let refused = prepared
                .device
                .run(&build_creation_command(&parent_text, &folder_name));
            set_folder_mode(parent.path(), OPEN_FOLDER_MODE).map_err(fail)?;
            let made_folders =
                fs::read_dir(parent.path()).map_err(fail)?.count();

            prop_assert!(refused.is_err(), "{refused:?}");
            prop_assert_eq!(made_folders, 0);
            Ok(())
        },
    );
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(COMMIT_CASES))]

    #[test]
    fn test_make_first_commit_property_an_unnamed_person_commits_as_agon(
        folder_name in folder_name_strategy(),
    ) {
        let root = create_temporary_folder().map_err(fail)?;
        let settings_path = root.path().join(EMPTY_SETTINGS_FILE);
        fs::write(&settings_path, "").map_err(fail)?;
        let environment = [
            (
                GLOBAL_SETTINGS_VARIABLE,
                settings_path.display().to_string(),
            ),
            (NO_SYSTEM_SETTINGS_VARIABLE, "1".to_owned()),
        ];
        let configuration = hosting_configuration(
            &root.path().join(DATA_FOLDER_NAME),
            pick_free_port().map_err(fail)?,
        );
        let process = NodeProcess::start(&ProcessSetup {
            configuration: &configuration,
            environment: &environment,
        })
        .map_err(fail)?;
        process.run(&build_hosted_account_command()).map_err(fail)?;

        let parent_text = root.path().display().to_string();
        process
            .run(&build_creation_command(&parent_text, &folder_name))
            .map_err(fail)?;
        let author = run_git(
            &root.path().join(&folder_name),
            &["log", "-1", "--format=%an <%ae>"],
        )
        .map_err(fail)?;

        prop_assert_eq!(author, FALLBACK_AUTHOR);
    }
}
