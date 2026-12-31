use proptest::prelude::*;
use serde_json::{Value, json};

use crate::device::library_and_project_command_properties::project_desk::{
    INVALID_PROJECT_NAMES, PROJECT_CASES, create_project, list_projects,
    repository_strategy,
};
use crate::support::command_builders::PreparedWorkspace;
use crate::support::command_handler_properties::handler_desk::uuid_text_strategy;
use crate::support::library_and_project_command_properties::library_desk::{
    valid_name_strategy, without_proofs,
};
use crate::support::node::approval_setting_command_tests::approval_choice;
use crate::support::prepared_workspace_checks::check_on_prepared_workspace;
use crate::support::property_failure::fail;

const FIRST_NAME: &str = "before";
const NEXT_NAME: &str = "after";
const DEFAULT_BRANCH: &str = "main";

fn update_command(
    project_id: &Value,
    name: &str,
    approval_policy: &Value,
) -> Value {
    json!({
        "command": "update_project",
        "project_id": project_id,
        "name": name,
        "approval_policy": approval_policy,
    })
}

pub(crate) fn update_project(
    prepared: &PreparedWorkspace,
    project_id: &Value,
    name: &str,
    approval_policy: &Value,
) -> Result<Value, String> {
    let command = update_command(project_id, name, approval_policy);
    prepared.device.run(&command)
}

fn place_field_strategy() -> impl Strategy<Value = (&'static str, Value)> {
    prop_oneof![
        uuid_text_strategy().prop_map(|id| ("workspace_id", json!(id))),
        repository_strategy().prop_map(|repository| {
            ("repositories", json!([repository.input(DEFAULT_BRANCH)]))
        }),
    ]
}

#[test]
fn test_handle_project_command_property_an_update_keeps_all_other_fields() {
    let drawn = (
        repository_strategy(),
        valid_name_strategy(),
        approval_choice(),
    );

    check_on_prepared_workspace(
        PROJECT_CASES,
        &drawn,
        |prepared, (repository, name, approval_policy)| {
            let inputs = [repository.input(DEFAULT_BRANCH)];
            let created =
                create_project(prepared, FIRST_NAME, &inputs).map_err(fail)?;
            let mut expected = list_projects(prepared, &prepared.workspace_id)
                .map_err(fail)?;
            for view in &mut expected {
                if view["project"]["id"] == created["id"] {
                    view["project"]["name"] = json!(name);
                    view["project"]["approval_policy"] =
                        approval_policy.clone();
                }
            }

            let updated = update_project(
                prepared,
                &created["id"],
                &name,
                &approval_policy,
            )
            .map_err(fail)?;

            let listed = list_projects(prepared, &prepared.workspace_id)
                .map_err(fail)?;
            prop_assert_eq!(&updated["name"], &json!(name));
            prop_assert_eq!(&updated["approval_policy"], &approval_policy);
            prop_assert_eq!(
                without_proofs(json!(listed)),
                without_proofs(json!(expected))
            );
            Ok(())
        },
    );
}

#[test]
fn test_handle_project_command_property_a_refused_update_saves_nothing() {
    let invalid_name =
        proptest::sample::select(INVALID_PROJECT_NAMES.to_vec());

    check_on_prepared_workspace(
        PROJECT_CASES,
        &invalid_name,
        |prepared, name| {
            let created =
                create_project(prepared, FIRST_NAME, &[]).map_err(fail)?;
            let before = list_projects(prepared, &prepared.workspace_id)
                .map_err(fail)?;

            let refused =
                update_project(prepared, &created["id"], name, &Value::Null);

            let after = list_projects(prepared, &prepared.workspace_id)
                .map_err(fail)?;
            let problem = refused.err().unwrap_or_default();
            prop_assert!(problem.starts_with("a name can"), "{}", problem);
            prop_assert_eq!(after, before);
            Ok(())
        },
    );
}

#[test]
fn test_handle_project_command_property_an_update_moves_no_project() {
    check_on_prepared_workspace(
        PROJECT_CASES,
        &place_field_strategy(),
        |prepared, (field, place)| {
            let created =
                create_project(prepared, FIRST_NAME, &[]).map_err(fail)?;
            let before = list_projects(prepared, &prepared.workspace_id)
                .map_err(fail)?;
            let mut command =
                update_command(&created["id"], NEXT_NAME, &Value::Null);
            command[field] = place;

            let refused = prepared.device.run(&command);

            let after = list_projects(prepared, &prepared.workspace_id)
                .map_err(fail)?;
            let problem = refused.err().unwrap_or_default();
            let expected = format!("unknown field `{field}`");
            prop_assert!(problem.contains(&expected), "{}", problem);
            prop_assert_eq!(after, before);
            Ok(())
        },
    );
}

#[test]
fn test_handle_project_command_property_an_unknown_project_is_not_created() {
    let drawn = (uuid_text_strategy(), valid_name_strategy());

    check_on_prepared_workspace(
        PROJECT_CASES,
        &drawn,
        |prepared, (unknown_project_id, name)| {
            let before = list_projects(prepared, &prepared.workspace_id)
                .map_err(fail)?;

            let refused = update_project(
                prepared,
                &json!(unknown_project_id),
                &name,
                &Value::Null,
            );

            let after = list_projects(prepared, &prepared.workspace_id)
                .map_err(fail)?;
            let expected =
                format!("project {unknown_project_id} was not found");
            prop_assert_eq!(refused, Err(expected));
            prop_assert_eq!(after, before);
            Ok(())
        },
    );
}
