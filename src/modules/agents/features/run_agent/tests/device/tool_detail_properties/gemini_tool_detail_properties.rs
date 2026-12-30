use agon_modules::agents::{AgentKind, FileChange, ToolAnswer, ToolCall};
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::run_agent::device::hub_files_and_terminal_properties::whole_output::read_events;
use crate::run_agent::device::tool_detail_properties::tool_detail_support::{
    MAXIMUM_OUTPUT_CHARACTERS, any_call_id, any_long_text, any_plain_text,
    any_relative_path, any_tool_name, inside_task_folder, is_capped_copy,
    read_tool_answers, read_tool_calls,
};

const TIMESTAMP: &str = "2026-10-30T09:12:01.512Z";

fn tool_use_line(
    tool_id: &str,
    tool_name: &str,
    parameters: &Value,
) -> String {
    json!({
        "type": "tool_use",
        "timestamp": TIMESTAMP,
        "tool_name": tool_name,
        "tool_id": tool_id,
        "parameters": parameters,
    })
    .to_string()
}

fn tool_result_line(
    tool_id: &str,
    status: &str,
    output: &str,
    error_message: Option<&str>,
) -> String {
    let mut line = json!({
        "type": "tool_result",
        "timestamp": TIMESTAMP,
        "tool_id": tool_id,
        "status": status,
        "output": output,
    });
    if let Some(message) = error_message {
        line["error"] = json!({"type": "tool_error", "message": message});
    }
    line.to_string()
}

fn read_single_gemini_call(line: String) -> Result<ToolCall, TestCaseError> {
    let calls = read_tool_calls(&read_events(AgentKind::GeminiCli, &[line]));
    match calls.as_slice() {
        [call] => Ok(call.clone()),
        _ => Err(TestCaseError::fail(format!("{calls:?}"))),
    }
}

fn read_single_gemini_answer(
    line: String,
) -> Result<ToolAnswer, TestCaseError> {
    let answers =
        read_tool_answers(&read_events(AgentKind::GeminiCli, &[line]));
    match answers.as_slice() {
        [answer] => Ok(answer.clone()),
        _ => Err(TestCaseError::fail(format!("{answers:?}"))),
    }
}

fn any_status() -> impl Strategy<Value = &'static str> {
    prop_oneof![Just("success"), Just("error")]
}

proptest! {
    #[test]
    fn test_read_tool_call_property_gemini_calls_keep_their_tool_id(
        tool_id in any_call_id(),
        tool_name in any_tool_name(),
        argument in any_plain_text(),
    ) {
        let parameters = json!({"argument": argument});
        let line = tool_use_line(&tool_id, &tool_name, &parameters);

        let call = read_single_gemini_call(line)?;

        prop_assert_eq!(&call.call_id, &tool_id);
        prop_assert_eq!(&call.tool, &tool_name);
        if tool_name != "run_shell_command" {
            let read_input: Value = serde_json::from_str(&call.input)
                .map_err(|error| TestCaseError::fail(error.to_string()))?;
            prop_assert_eq!(read_input, parameters);
        }
    }

    #[test]
    fn test_read_input_text_property_gemini_shell_input_is_the_command(
        command in any_plain_text(),
        directory in any_plain_text(),
    ) {
        let parameters = json!({"command": command, "directory": directory});
        let line = tool_use_line("shell-1", "run_shell_command", &parameters);

        let call = read_single_gemini_call(line)?;

        prop_assert_eq!(call.input, command);
        prop_assert!(call.file_changes.is_empty());
    }

    #[test]
    fn test_read_file_changes_property_gemini_replace_and_write_change(
        relative_path in any_relative_path(),
        old_text in any_plain_text(),
        new_text in any_plain_text(),
        is_replacement in any::<bool>(),
    ) {
        let path = inside_task_folder(&relative_path);
        let (tool_name, parameters, expected_old_text) = if is_replacement {
            let parameters = json!({
                "file_path": path,
                "old_string": old_text,
                "new_string": new_text,
            });
            ("replace", parameters, old_text.clone())
        } else {
            let parameters = json!({"file_path": path, "content": new_text});
            ("write_file", parameters, String::new())
        };
        let line = tool_use_line("edit-1", tool_name, &parameters);

        let call = read_single_gemini_call(line)?;

        let expected = vec![FileChange {
            path: relative_path,
            old_text: expected_old_text,
            new_text,
        }];
        prop_assert_eq!(call.file_changes, expected);
    }

    #[test]
    fn test_describe_tool_result_property_answers_keep_their_tool_id(
        tool_id in any_call_id(),
        status in any_status(),
        output in any_plain_text(),
    ) {
        let line = tool_result_line(&tool_id, status, &output, None);

        let answer = read_single_gemini_answer(line)?;

        prop_assert_eq!(answer.output.call_id, tool_id);
        prop_assert_eq!(answer.output.text, output);
        prop_assert_eq!(answer.has_failed, status == "error");
    }

    #[test]
    fn test_choose_answer_text_property_errors_answer_with_the_message(
        output in any_plain_text(),
        message in "[a-zA-Z][a-zA-Z0-9 .:]{0,30}",
    ) {
        let line =
            tool_result_line("read-1", "error", &output, Some(&message));

        let answer = read_single_gemini_answer(line)?;

        prop_assert_eq!(answer.output.text, message);
        prop_assert!(answer.has_failed);
    }

    #[test]
    fn test_shorten_within_characters_property_gemini_outputs_in_cap(
        output in any_long_text(),
        status in any_status(),
    ) {
        let line = tool_result_line("read-1", status, &output, None);

        let answer = read_single_gemini_answer(line)?;

        prop_assert!(is_capped_copy(
            &answer.output.text,
            &output,
            MAXIMUM_OUTPUT_CHARACTERS
        ));
    }
}
