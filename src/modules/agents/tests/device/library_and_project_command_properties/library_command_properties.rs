use proptest::collection::vec;
use proptest::prelude::*;
use proptest::test_runner::{Config, TestRunner};
use serde_json::{Value, json};

use crate::support::command_builders::PreparedWorkspace;
use crate::support::command_handler_properties::handler_desk::create_workspace;
use crate::support::folder_checks::prepared_or_panic;
use crate::support::library_and_project_command_properties::library_desk::{
    LIBRARY_CASES, create_rule, create_skill, everywhere_scope, find_listed,
    free_text_strategy, list_library, skill_fields_strategy,
    valid_name_strategy, worded_title_strategy, workspace_scope,
};
use crate::support::prepared_workspace_checks::check_on_prepared_workspace;
use crate::support::property_failure::fail;

const MOST_SWITCHES: usize = 5;
const MOST_RULES: usize = 4;
const CREATED_SOURCE: &str = "created";
const SHORTEST_SECRET: usize = 8;
const RULE_TITLE_START: &str = "Rule number ";
const SECOND_WORKSPACE_NAME: &str = "second";

fn own_scopes_strategy() -> impl Strategy<Value = Vec<bool>> {
    vec(any::<bool>(), 1..=MOST_RULES)
}

fn aim_scopes(
    prepared: &PreparedWorkspace,
    own_scopes: &[bool],
) -> Result<Vec<Value>, TestCaseError> {
    let second_id = create_workspace(&prepared.device, SECOND_WORKSPACE_NAME)
        .map_err(fail)?;
    let mut scopes = Vec::new();
    for is_own in own_scopes {
        let workspace_id = if *is_own {
            &prepared.workspace_id
        } else {
            &second_id
        };
        scopes.push(workspace_scope(workspace_id));
    }
    Ok(scopes)
}

fn check_only_own_are_listed(
    listed: &[Value],
    created_items: &[Value],
    own_scopes: &[bool],
) -> Result<(), TestCaseError> {
    let mut own_count = 0;
    for (created, is_own) in created_items.iter().zip(own_scopes) {
        let is_listed = find_listed(listed, &created["id"]).is_some();
        prop_assert_eq!(is_listed, *is_own, "{:?}", listed);
        own_count += usize::from(*is_own);
    }
    prop_assert_eq!(listed.len(), own_count);
    Ok(())
}

#[test]
fn test_handle_library_command_property_a_created_skill_is_listed_as_sent() {
    check_on_prepared_workspace(
        LIBRARY_CASES,
        &skill_fields_strategy(),
        |prepared, fields| {
            let scope = everywhere_scope();
            let created =
                create_skill(prepared, &fields, &scope).map_err(fail)?;
            let skills =
                list_library(prepared, "list_skills").map_err(fail)?;
            let listed = find_listed(&skills, &created["id"]);

            prop_assert_eq!(listed, Some(created.clone()));
            prop_assert_eq!(&created["name"], &json!(fields.name));
            prop_assert_eq!(&created["summary"], &json!(fields.summary));
            prop_assert_eq!(
                &created["instructions"],
                &json!(fields.instructions)
            );
            prop_assert_eq!(&created["usage"], &json!(fields.usage));
            prop_assert_eq!(
                &created["improvement"],
                &json!(fields.improvement)
            );
            prop_assert_eq!(&created["scope"], &scope);
            prop_assert_eq!(&created["source"], &json!(CREATED_SOURCE));
            prop_assert_eq!(&created["history"], &json!([]));
            Ok(())
        },
    );
}

#[test]
fn test_handle_library_command_property_the_last_rule_switch_is_kept() {
    let switch_sequences = vec(any::<bool>(), 1..=MOST_SWITCHES);

    check_on_prepared_workspace(
        LIBRARY_CASES,
        &switch_sequences,
        |prepared, switches| {
            let created =
                create_rule(prepared, "Keep it", "", &everywhere_scope())
                    .map_err(fail)?;
            for enabled in &switches {
                let switch_reply = prepared.device.run(&json!({
                    "command": "set_rule_enabled",
                    "rule_id": created["id"],
                    "enabled": enabled,
                }));
                prop_assert_eq!(switch_reply, Ok(Value::Null));
            }
            let rules = list_library(prepared, "list_rules").map_err(fail)?;
            let listed = find_listed(&rules, &created["id"]);

            let last_switch = switches.last().copied();
            let listed_switch =
                listed.and_then(|rule| rule["enabled"].as_bool());
            prop_assert_eq!(listed_switch, last_switch);
            prop_assert_eq!(&created["enabled"], &json!(true));
            Ok(())
        },
    );
}

#[test]
fn test_handle_library_command_property_foreign_skills_stay_hidden() {
    let mut runner = TestRunner::new(Config::with_cases(LIBRARY_CASES));
    let drawn = (skill_fields_strategy(), own_scopes_strategy());

    let outcome = runner.run(&drawn, |(fields, own_scopes)| {
        let prepared = prepared_or_panic();
        let mut created_skills = Vec::new();
        for scope in aim_scopes(&prepared, &own_scopes)? {
            let created =
                create_skill(&prepared, &fields, &scope).map_err(fail)?;
            created_skills.push(created);
        }

        let skills = list_library(&prepared, "list_skills").map_err(fail)?;
        check_only_own_are_listed(&skills, &created_skills, &own_scopes)
    });

    assert!(outcome.is_ok(), "{outcome:?}");
}

#[test]
fn test_list_usable_skills_property_skills_of_a_second_workspace_stay_there() {
    check_on_prepared_workspace(
        LIBRARY_CASES,
        &(skill_fields_strategy(), valid_name_strategy()),
        |prepared, (fields, workspace_name)| {
            let second_id =
                create_workspace(&prepared.device, &workspace_name)
                    .map_err(fail)?;
            let scope = workspace_scope(&second_id);
            let created =
                create_skill(prepared, &fields, &scope).map_err(fail)?;

            let skills =
                list_library(prepared, "list_skills").map_err(fail)?;

            prop_assert_eq!(find_listed(&skills, &created["id"]), None);
            Ok(())
        },
    );
}

#[test]
fn test_list_rules_in_property_lists_exactly_the_rules_in_scope() {
    let mut runner = TestRunner::new(Config::with_cases(LIBRARY_CASES));
    let outcome = runner.run(&own_scopes_strategy(), |own_scopes| {
        let prepared = prepared_or_panic();
        let mut created_rules = Vec::new();
        for scope in aim_scopes(&prepared, &own_scopes)? {
            let created = create_rule(&prepared, "Ask first", "", &scope)
                .map_err(fail)?;
            created_rules.push(created);
        }

        let rules = list_library(&prepared, "list_rules").map_err(fail)?;
        check_only_own_are_listed(&rules, &created_rules, &own_scopes)
    });

    assert!(outcome.is_ok(), "{outcome:?}");
}

#[test]
fn test_list_rules_in_property_details_survive_sealing() {
    let drawn = (worded_title_strategy(), free_text_strategy());

    check_on_prepared_workspace(
        LIBRARY_CASES,
        &drawn,
        |prepared, (title, details)| {
            let scope = everywhere_scope();
            let created = create_rule(prepared, &title, &details, &scope)
                .map_err(fail)?;
            let rules = list_library(prepared, "list_rules").map_err(fail)?;
            let listed = find_listed(&rules, &created["id"]);

            prop_assert_eq!(listed, Some(created.clone()));
            prop_assert_eq!(&created["title"], &json!(title));
            prop_assert_eq!(&created["details"], &json!(details));
            let stored = prepared.server.read_stored_state().map_err(fail)?;
            let is_worded = details.chars().any(char::is_alphanumeric);
            if details.chars().count() > SHORTEST_SECRET && is_worded {
                prop_assert!(!stored.contains(&details), "{}", details);
            }
            Ok(())
        },
    );
}

#[test]
fn test_list_rules_in_property_markdown_shows_only_listed_rules() {
    let mut runner = TestRunner::new(Config::with_cases(LIBRARY_CASES));
    let outcome = runner.run(&own_scopes_strategy(), |own_scopes| {
        let prepared = prepared_or_panic();
        let aimed_scopes = aim_scopes(&prepared, &own_scopes)?;
        for (index, scope) in aimed_scopes.iter().enumerate() {
            let title = format!("{RULE_TITLE_START}{index}");
            create_rule(&prepared, &title, "", scope).map_err(fail)?;
        }
        let shown = prepared
            .device
            .run(&json!({
                "command": "show_agents_markdown",
                "workspace_id": prepared.workspace_id,
                "project_id": prepared.project_id,
            }))
            .map_err(fail)?;

        let markdown = shown["markdown"].as_str().unwrap_or_default();
        for (index, is_own) in own_scopes.iter().enumerate() {
            let title = format!("{RULE_TITLE_START}{index}");
            let rule_line = format!("- {title}.");
            let is_shown = markdown.lines().any(|line| line == rule_line);
            prop_assert_eq!(is_shown, *is_own, "{}", markdown);
        }
        Ok(())
    });

    assert!(outcome.is_ok(), "{outcome:?}");
}
