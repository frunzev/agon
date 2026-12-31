use proptest::collection::vec;
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::add_project::device::library_and_project_command_properties::project_update_properties::update_project;
use crate::device::library_and_project_command_properties::folder_desk::{
    ANOTHER_COMPUTER_END, OTHER_DEVICE_ID, create_temporary_folder,
    render_local_address,
};
use crate::device::library_and_project_command_properties::project_desk::{
    DrawnRepository, PROJECT_CASES, create_project, find_project_view,
    list_projects, repository_strategy,
};
use crate::support::command_builders::PreparedWorkspace;
use crate::support::library_and_project_command_properties::library_desk::without_proofs;
use crate::support::node::approval_setting_command_tests::approval_choice;
use crate::support::prepared_workspace_checks::check_on_prepared_workspace;
use crate::support::property_failure::fail;

const FEWEST_REPOSITORIES: usize = 2;
const MOST_REPOSITORIES: usize = 3;
const PROJECT_NAME: &str = "edited";
const FIRST_BRANCH: &str = "main";
const BRANCH_PATTERN: &str = "[a-z][a-z0-9/-]{0,12}";

fn update_repository(
    prepared: &PreparedWorkspace,
    project_id: &Value,
    repository: &Value,
) -> Result<Value, String> {
    prepared.device.run(&json!({
        "command": "update_repository",
        "project_id": project_id,
        "repository": repository,
    }))
}

fn read_listed_project(
    prepared: &PreparedWorkspace,
    project_id: &Value,
) -> Result<Value, TestCaseError> {
    let views =
        list_projects(prepared, &prepared.workspace_id).map_err(fail)?;
    let view = find_project_view(&views, project_id).unwrap_or_default();
    Ok(view["project"].clone())
}

fn number_repositories(drawn: Vec<DrawnRepository>) -> Vec<DrawnRepository> {
    let mut numbered = Vec::new();
    for (position, repository) in drawn.into_iter().enumerate() {
        let path = format!("{}-{position}", repository.path);
        numbered.push(DrawnRepository { path, ..repository });
    }
    numbered
}

#[test]
fn test_handle_project_command_property_a_changed_repository_keeps_its_place()
{
    let drawn = (
        vec(
            repository_strategy(),
            FEWEST_REPOSITORIES..=MOST_REPOSITORIES,
        ),
        repository_strategy(),
        BRANCH_PATTERN,
        approval_choice(),
    );

    check_on_prepared_workspace(
        PROJECT_CASES,
        &drawn,
        |prepared, (drawn_repositories, changes, branch, policy)| {
            let repositories = number_repositories(drawn_repositories);
            let mut inputs = Vec::new();
            for repository in &repositories {
                inputs.push(repository.input(FIRST_BRANCH));
            }
            let created = create_project(prepared, PROJECT_NAME, &inputs)
                .map_err(fail)?;
            let renamed = update_project(
                prepared,
                &created["id"],
                PROJECT_NAME,
                &policy,
            )
            .map_err(fail)?;
            let mut expected = without_proofs(renamed);

            for (position, repository) in repositories.iter().enumerate() {
                let changed = DrawnRepository {
                    path: repository.path.clone(),
                    ..changes.clone()
                };
                let updated = update_repository(
                    prepared,
                    &created["id"],
                    &changed.input(&branch),
                )
                .map_err(fail)?;

                expected["repositories"][position] = json!({
                    "address": repository.canonical_address(),
                    "default_branch": branch,
                    "agent_access": changed.agent_access,
                });
                prop_assert_eq!(&without_proofs(updated), &expected);
            }

            let listed = read_listed_project(prepared, &created["id"])?;
            prop_assert_eq!(without_proofs(listed), expected);
            Ok(())
        },
    );
}

#[test]
fn test_handle_project_command_property_an_unlisted_repository_is_refused() {
    let drawn = (repository_strategy(), repository_strategy());

    check_on_prepared_workspace(
        PROJECT_CASES,
        &drawn,
        |prepared, (listed, unlisted)| {
            prop_assume!(listed.path != unlisted.path);
            let inputs = [listed.input(FIRST_BRANCH)];
            let created = create_project(prepared, PROJECT_NAME, &inputs)
                .map_err(fail)?;

            let refused = update_repository(
                prepared,
                &created["id"],
                &unlisted.input(FIRST_BRANCH),
            );

            let after = read_listed_project(prepared, &created["id"])?;
            let expected = format!(
                "the repository {} is not part of the project",
                unlisted.canonical_address()
            );
            prop_assert_eq!(refused, Err(expected));
            prop_assert_eq!(after, created);
            Ok(())
        },
    );
}

#[test]
fn test_handle_project_command_property_a_folder_elsewhere_is_refused() {
    check_on_prepared_workspace(
        PROJECT_CASES,
        &repository_strategy(),
        |prepared, listed| {
            let mut repository = listed.input(FIRST_BRANCH);
            let created = create_project(
                prepared,
                PROJECT_NAME,
                std::slice::from_ref(&repository),
            )
            .map_err(fail)?;
            let folder = create_temporary_folder().map_err(fail)?;
            let address = render_local_address(OTHER_DEVICE_ID, folder.path());
            repository["address"] = json!(address);

            let refused =
                update_repository(prepared, &created["id"], &repository);

            let after = read_listed_project(prepared, &created["id"])?;
            let folder_text = folder.path().display();
            let expected =
                format!("the folder {folder_text} {ANOTHER_COMPUTER_END}");
            prop_assert_eq!(refused, Err(expected));
            prop_assert_eq!(after, created);
            Ok(())
        },
    );
}
