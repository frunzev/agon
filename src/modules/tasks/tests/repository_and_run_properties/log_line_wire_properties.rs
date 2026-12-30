use agon_modules::agents::{FileChange, ToolCall, ToolOutput};
use agon_modules::tasks::LogLine;
use proptest::collection::vec;
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::support::business_rules::entity_strategies::ordinary_timestamp;

const LARGEST_FILE_CHANGE_COUNT: usize = 4;
const TOOL_CALL_FIELDS: [&str; 4] =
    ["call_id", "tool", "input", "file_changes"];
const FILE_CHANGE_FIELDS: [&str; 3] = ["path", "old_text", "new_text"];
const TOOL_OUTPUT_FIELDS: [&str; 2] = ["call_id", "text"];

#[derive(Clone, Debug)]
enum ToolDetail {
    Nothing,
    Call(ToolCall),
    Output(ToolOutput),
}

fn any_file_change() -> impl Strategy<Value = FileChange> {
    (any::<String>(), any::<String>(), any::<String>()).prop_map(
        |(path, old_text, new_text)| FileChange {
            path,
            old_text,
            new_text,
        },
    )
}

fn any_tool_call() -> impl Strategy<Value = ToolCall> {
    (
        any::<String>(),
        any::<String>(),
        any::<String>(),
        vec(any_file_change(), 0..LARGEST_FILE_CHANGE_COUNT),
    )
        .prop_map(|(call_id, tool, input, file_changes)| ToolCall {
            call_id,
            tool,
            input,
            file_changes,
        })
}

fn any_tool_output() -> impl Strategy<Value = ToolOutput> {
    (any::<String>(), any::<String>()).prop_map(|(call_id, text)| ToolOutput {
        call_id,
        text,
        file_diffs: Vec::new(),
    })
}

fn any_tool_detail() -> impl Strategy<Value = ToolDetail> {
    prop_oneof![
        Just(ToolDetail::Nothing),
        any_tool_call().prop_map(ToolDetail::Call),
        any_tool_output().prop_map(ToolDetail::Output),
    ]
}

fn any_log_line() -> impl Strategy<Value = LogLine> {
    (
        ordinary_timestamp(),
        any::<String>(),
        any::<String>(),
        any::<bool>(),
        any_tool_detail(),
    )
        .prop_map(|(at, step_name, text, is_error, tool_detail)| {
            let (tool_call, tool_output) = match tool_detail {
                ToolDetail::Nothing => (None, None),
                ToolDetail::Call(call) => (Some(call), None),
                ToolDetail::Output(output) => (None, Some(output)),
            };
            LogLine {
                at,
                step_name,
                text,
                is_error,
                tool_call,
                tool_output,
            }
        })
}

fn read_field_names(wire_object: &Value) -> Vec<String> {
    let Some(fields) = wire_object.as_object() else {
        return Vec::new();
    };
    let mut field_names: Vec<String> = fields.keys().cloned().collect();
    field_names.sort();
    field_names
}

fn sorted_names(names: &[&str]) -> Vec<String> {
    let mut sorted: Vec<String> =
        names.iter().map(|name| (*name).to_owned()).collect();
    sorted.sort();
    sorted
}

proptest! {
    #[test]
    fn test_log_line_property_round_trips_through_json(
        line in any_log_line(),
    ) {
        let wire_text = serde_json::to_string(&line)
            .map_err(|error| TestCaseError::fail(error.to_string()))?;

        let parsed: LogLine = serde_json::from_str(&wire_text)
            .map_err(|error| TestCaseError::fail(error.to_string()))?;

        prop_assert_eq!(parsed, line);
    }

    #[test]
    fn test_log_line_property_old_json_without_tool_details_still_parses(
        at in ordinary_timestamp(),
        step_name in any::<String>(),
        text in any::<String>(),
        is_error in any::<bool>(),
    ) {
        let old_wire = json!({
            "at": at,
            "step_name": step_name,
            "text": text,
            "is_error": is_error,
        });

        let parsed: LogLine = serde_json::from_value(old_wire)
            .map_err(|error| TestCaseError::fail(error.to_string()))?;

        let expected = LogLine {
            at,
            step_name,
            text,
            is_error,
            tool_call: None,
            tool_output: None,
        };
        prop_assert_eq!(parsed, expected);
    }

    #[test]
    fn test_log_line_property_absent_tool_details_are_not_sent(
        line in any_log_line(),
    ) {
        let wire = serde_json::to_value(&line)
            .map_err(|error| TestCaseError::fail(error.to_string()))?;

        prop_assert_eq!(
            wire.get("tool_call").is_some(),
            line.tool_call.is_some()
        );
        prop_assert_eq!(
            wire.get("tool_output").is_some(),
            line.tool_output.is_some()
        );
        prop_assert_eq!(wire.get("text"), Some(&json!(line.text)));
        prop_assert_eq!(wire.get("is_error"), Some(&json!(line.is_error)));
    }

    #[test]
    fn test_log_line_property_tool_details_use_the_contract_field_names(
        call in any_tool_call(),
        output in any_tool_output(),
    ) {
        let call_wire = serde_json::to_value(&call)
            .map_err(|error| TestCaseError::fail(error.to_string()))?;
        let output_wire = serde_json::to_value(&output)
            .map_err(|error| TestCaseError::fail(error.to_string()))?;

        prop_assert_eq!(
            read_field_names(&call_wire),
            sorted_names(&TOOL_CALL_FIELDS)
        );
        prop_assert_eq!(
            read_field_names(&output_wire),
            sorted_names(&TOOL_OUTPUT_FIELDS)
        );
        let changes = call_wire["file_changes"].as_array().cloned();
        let changes = changes.unwrap_or_default();
        prop_assert_eq!(changes.len(), call.file_changes.len());
        for change in &changes {
            prop_assert_eq!(
                read_field_names(change),
                sorted_names(&FILE_CHANGE_FIELDS)
            );
        }
    }

    #[test]
    fn test_log_line_property_peers_ignore_unknown_detail_fields(
        line in any_log_line(),
        extra_value in any::<String>(),
    ) {
        let mut wire = serde_json::to_value(&line)
            .map_err(|error| TestCaseError::fail(error.to_string()))?;
        wire["field_from_a_newer_peer"] = json!(extra_value);

        let parsed: LogLine = serde_json::from_value(wire)
            .map_err(|error| TestCaseError::fail(error.to_string()))?;

        prop_assert_eq!(parsed, line);
    }
}
