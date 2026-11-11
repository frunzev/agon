use orchestration_core::tool_activity::{FileChange, ToolCall};
use orchestration_core::workflow::AgentKind;
use proptest::collection::vec;
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::agent_streams::codex_lines::{
    any_file_change_kind, completed_line, started_line,
};
use crate::tool_detail_properties::tool_detail_support::{
    MAXIMUM_INPUT_CHARACTERS, any_call_id, any_long_text, any_plain_text,
    any_relative_path, any_tool_name, codex_command_item, inside_task_folder,
    is_capped_copy, read_events, read_tool_calls,
};

const LARGEST_CHANGE_COUNT: usize = 4;

fn tool_call_item(item_id: &str, tool: &str, arguments: &Value) -> Value {
    json!({
        "id": item_id,
        "type": "mcp_tool_call",
        "server": "github",
        "tool": tool,
        "arguments": arguments,
        "result": null,
        "error": null,
        "status": "in_progress",
    })
}

fn read_codex_calls(lines: &[String]) -> Vec<ToolCall> {
    read_tool_calls(&read_events(AgentKind::Codex, lines))
}

fn read_single_codex_call(line: String) -> Result<ToolCall, TestCaseError> {
    let calls = read_codex_calls(&[line]);
    match calls.as_slice() {
        [call] => Ok(call.clone()),
        _ => Err(TestCaseError::fail(format!("{calls:?}"))),
    }
}

fn shell_call(item_id: &str, script: &str) -> ToolCall {
    ToolCall {
        call_id: item_id.to_owned(),
        tool: "shell".to_owned(),
        input: script.to_owned(),
        file_changes: Vec::new(),
    }
}

proptest! {
    #[test]
    fn test_run_command_property_carries_the_whole_script(
        item_id in any_call_id(),
        script in any_plain_text(),
        is_wrapped in any::<bool>(),
    ) {
        prop_assume!(!script.contains('\''));
        let command = if is_wrapped {
            format!("/bin/zsh -lc '{script}'")
        } else {
            script.clone()
        };
        let item = codex_command_item(&item_id, &command, "in_progress", "");

        let calls = read_codex_calls(&[started_line(&item)]);

        let expected_script = if is_wrapped {
            script.clone()
        } else {
            script.trim().to_owned()
        };
        prop_assert_eq!(calls, vec![shell_call(&item_id, &expected_script)]);
    }

    #[test]
    fn test_run_command_property_task_folder_becomes_relative(
        relative_path in any_relative_path(),
    ) {
        let path = inside_task_folder(&relative_path);
        let task_folder = inside_task_folder("");
        let command =
            format!("/bin/bash -lc 'cd {task_folder} && cat \"{path}\"'");
        let item = codex_command_item("item_1", &command, "in_progress", "");

        let calls = read_codex_calls(&[started_line(&item)]);

        let expected = format!("cd . && cat \"{relative_path}\"");
        prop_assert_eq!(calls, vec![shell_call("item_1", &expected)]);
    }

    #[test]
    fn test_fit_tool_call_property_command_input_stays_within_cap(
        script in any_long_text(),
    ) {
        let item = codex_command_item("item_1", &script, "in_progress", "");

        let call = read_single_codex_call(started_line(&item))?;

        prop_assert!(is_capped_copy(
            &call.input,
            script.trim(),
            MAXIMUM_INPUT_CHARACTERS
        ));
    }

    #[test]
    fn test_use_mcp_tool_property_carries_the_arguments(
        item_id in any_call_id(),
        tool in any_tool_name(),
        argument in any_plain_text(),
    ) {
        let arguments = json!({"owner": argument, "count": 3});
        let item = tool_call_item(&item_id, &tool, &arguments);

        let call = read_single_codex_call(started_line(&item))?;

        prop_assert_eq!(&call.call_id, &item_id);
        prop_assert_eq!(&call.tool, &tool);
        let read_arguments: Value = serde_json::from_str(&call.input)
            .map_err(|error| TestCaseError::fail(error.to_string()))?;
        prop_assert_eq!(read_arguments, arguments);
    }

    #[test]
    fn test_use_mcp_tool_property_arguments_never_pass_the_cap(
        argument in any_long_text(),
    ) {
        let arguments = json!({"text": argument});
        let item = tool_call_item("item_1", "write_notes", &arguments);

        let call = read_single_codex_call(started_line(&item))?;

        let printed_arguments = format!("{arguments:#}");
        prop_assert!(is_capped_copy(
            &call.input,
            &printed_arguments,
            MAXIMUM_INPUT_CHARACTERS
        ));
    }

    #[test]
    fn test_print_tool_input_property_missing_arguments_give_no_text(
        item_id in any_call_id(),
        tool in any_tool_name(),
    ) {
        let item = tool_call_item(&item_id, &tool, &Value::Null);

        let call = read_single_codex_call(started_line(&item))?;

        prop_assert_eq!(call.input, "");
    }

    #[test]
    fn test_change_files_property_each_change_names_its_path(
        item_id in any_call_id(),
        changes in vec(
            (any_relative_path(), any_file_change_kind()),
            0..LARGEST_CHANGE_COUNT,
        ),
    ) {
        let mut rendered_changes = Vec::new();
        let mut expected = Vec::new();
        for (relative_path, (kind, _verb)) in &changes {
            let path = inside_task_folder(relative_path);
            rendered_changes.push(json!({"path": path, "kind": kind}));
            expected.push(ToolCall {
                call_id: item_id.clone(),
                tool: "apply_patch".to_owned(),
                input: String::new(),
                file_changes: vec![FileChange {
                    path: relative_path.clone(),
                    old_text: String::new(),
                    new_text: String::new(),
                }],
            });
        }
        let item = json!({
            "id": item_id,
            "type": "file_change",
            "changes": rendered_changes,
            "status": "completed",
        });

        let calls = read_codex_calls(&[completed_line(&item)]);

        prop_assert_eq!(calls, expected);
    }

    #[test]
    fn test_search_the_web_property_carries_the_query(
        item_id in any_call_id(),
        query in any_plain_text(),
    ) {
        let item =
            json!({"id": item_id, "type": "web_search", "query": query});

        let call = read_single_codex_call(completed_line(&item))?;

        let expected = ToolCall {
            call_id: item_id.clone(),
            tool: "web_search".to_owned(),
            input: query.clone(),
            file_changes: Vec::new(),
        };
        prop_assert_eq!(call, expected);
    }

    #[test]
    fn test_search_the_web_property_long_queries_stay_within_the_cap(
        query in any_long_text(),
    ) {
        let item = json!({"id": "ws_1", "type": "web_search", "query": query});

        let call = read_single_codex_call(completed_line(&item))?;

        prop_assert!(is_capped_copy(
            &call.input,
            &query,
            MAXIMUM_INPUT_CHARACTERS
        ));
    }
}
