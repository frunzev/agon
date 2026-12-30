use proptest::prelude::*;
use serde_json::{Value, json};

use crate::support::command_builders::PreparedWorkspace;
use crate::support::prepared_workspace_checks::check_on_prepared_workspace;
use crate::support::property_failure::fail;

const REVIEW_CASES: u32 = 2;
const REPOSITORY_ADDRESS: &str = "github.com/acme/app";
const IMPORTANCES: [&str; 3] = ["high", "medium", "low"];

fn build_choice(feature: &str, scenario: &str, importance: &Value) -> Value {
    json!({
        "repository_address": REPOSITORY_ADDRESS,
        "feature": feature,
        "scenario": scenario,
        "importance": importance,
        "approved": importance.is_string(),
    })
}

fn set_review(
    prepared: &PreparedWorkspace,
    choice: &Value,
) -> Result<Value, String> {
    prepared.device.run(&json!({
        "command": "set_requirement_review",
        "project_id": prepared.project_id,
        "choice": choice,
    }))
}

fn list_reviews(prepared: &PreparedWorkspace) -> Result<Value, String> {
    prepared.device.run(&json!({
        "command": "list_requirement_reviews",
        "project_id": prepared.project_id,
    }))
}

#[test]
fn test_set_requirement_review_property_a_review_is_kept_until_cleared() {
    let cases = (
        "[a-z]{1,12}\\.feature",
        "[A-Z][a-z ]{1,20}[a-z]",
        prop::sample::select(IMPORTANCES.to_vec()),
    );

    check_on_prepared_workspace(
        REVIEW_CASES,
        &cases,
        |prepared, (feature, scenario, importance)| {
            let chosen = build_choice(&feature, &scenario, &json!(importance));
            let answered = set_review(prepared, &chosen).map_err(fail)?;
            let listed = list_reviews(prepared).map_err(fail)?;
            let cleared = build_choice(&feature, &scenario, &Value::Null);
            set_review(prepared, &cleared).map_err(fail)?;
            let left = list_reviews(prepared).map_err(fail)?;

            prop_assert_eq!(&listed, &answered);
            let review = &listed[0];
            prop_assert_eq!(&review["feature"], &json!(feature));
            prop_assert_eq!(&review["scenario"], &json!(scenario));
            prop_assert_eq!(&review["importance"], &json!(importance));
            prop_assert!(review["approval"]["approved_by"].is_string());
            prop_assert_eq!(left, json!([]));
            Ok(())
        },
    );
}

#[test]
fn test_set_requirement_review_property_other_files_send_nothing() {
    check_on_prepared_workspace(
        REVIEW_CASES,
        &"[a-z]{1,12}\\.(rs|dart|md)",
        |prepared, file_name| {
            let requests_before = prepared.server.recorded_requests().len();
            let choice = build_choice(&file_name, "Opens", &json!("high"));
            let refused = set_review(prepared, &choice);
            let requests_after = prepared.server.recorded_requests().len();

            let problem = refused.err().unwrap_or_default();
            prop_assert!(problem.contains(&file_name), "{}", problem);
            prop_assert_eq!(requests_after, requests_before);
            Ok(())
        },
    );
}
