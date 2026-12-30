use proptest::prelude::*;
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::support::command_builders::PreparedWorkspace;
use crate::support::folder_checks::check_folder;
use crate::support::git_folders::create_named_git_folder;
use crate::support::json_text::read_text;
use crate::support::prepared_workspace_checks::check_on_prepared_workspace;
use crate::support::property_failure::fail;

const FOLDER_CASES: u32 = 2;
const FOLDER_NAME_PATTERN: &str = "[a-z][a-z0-9]{0,8}";
const OTHER_DEVICE: &str = "77b1e0";

fn read_device_id(prepared: &PreparedWorkspace) -> Result<String, String> {
    let status = prepared.device.run(&json!({ "command": "status" }))?;
    read_text(&status, "/device_id")
}

fn create_project_with(
    prepared: &PreparedWorkspace,
    address: &str,
) -> Result<Value, String> {
    prepared.device.run(&json!({
        "command": "create_project",
        "workspace_id": prepared.workspace_id,
        "name": "billing",
        "repositories": [{
            "address": address,
            "default_branch": "main",
            "agent_access": "push_after_approval",
        }],
    }))
}

#[test]
fn test_check_local_folder_property_names_this_device_and_its_branch() {
    let strategy = (FOLDER_NAME_PATTERN, "[a-z][a-z0-9-]{0,8}[a-z0-9]");

    check_on_prepared_workspace(
        FOLDER_CASES,
        &strategy,
        |prepared, (name, branch)| {
            let parent = TempDir::new().map_err(fail)?;
            let folder =
                create_named_git_folder(parent.path(), &name, &branch)
                    .map_err(fail)?;
            let path = folder.display().to_string();
            let device_id = read_device_id(prepared).map_err(fail)?;

            let checked =
                check_folder(prepared, &format!("{path}/")).map_err(fail)?;

            let expected_address = format!("local:{device_id}:{path}");
            prop_assert_eq!(&checked["address"], &json!(expected_address));
            prop_assert_eq!(&checked["default_branch"], &json!(branch));
            Ok(())
        },
    );
}

#[test]
fn test_check_local_folder_property_refuses_missing_and_relative_folders() {
    check_on_prepared_workspace(
        FOLDER_CASES,
        &FOLDER_NAME_PATTERN,
        |prepared, name| {
            let parent = TempDir::new().map_err(fail)?;
            let missing_folder = parent.path().join(format!("{name}-missing"));
            let relative_folder = name.clone();

            let missing =
                check_folder(prepared, &missing_folder.display().to_string());
            let relative = check_folder(prepared, &relative_folder);

            let missing_problem = missing.err().unwrap_or_default();
            let relative_problem = relative.err().unwrap_or_default();
            prop_assert!(missing_problem.contains("does not exist"));
            prop_assert!(relative_problem.contains("not an absolute path"));
            Ok(())
        },
    );
}

#[test]
fn test_create_project_property_takes_only_folders_of_this_device() {
    check_on_prepared_workspace(
        FOLDER_CASES,
        &FOLDER_NAME_PATTERN,
        |prepared, name| {
            let parent = TempDir::new().map_err(fail)?;
            let folder = create_named_git_folder(parent.path(), &name, "main")
                .map_err(fail)?;
            let path = folder.display().to_string();
            let checked = check_folder(prepared, &path).map_err(fail)?;
            let own_address = read_text(&checked, "/address").map_err(fail)?;
            let foreign_address = format!("local:{OTHER_DEVICE}:{path}");
            let gone_address = format!("{own_address}-gone");

            let own = create_project_with(prepared, &own_address);
            let foreign = create_project_with(prepared, &foreign_address);
            let gone = create_project_with(prepared, &gone_address);

            let own = own.map_err(fail)?;
            prop_assert_eq!(
                &own["repositories"][0]["address"],
                &json!(own_address)
            );
            let foreign_problem = foreign.err().unwrap_or_default();
            let gone_problem = gone.err().unwrap_or_default();
            prop_assert!(foreign_problem.contains("is on another computer"));
            prop_assert!(gone_problem.contains("does not exist"));
            Ok(())
        },
    );
}
