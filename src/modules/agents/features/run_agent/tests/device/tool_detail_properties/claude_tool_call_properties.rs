use agon_modules::agents::AgentKind;
use proptest::collection::vec;
use proptest::prelude::*;
use serde_json::{Map, Value, json};

use crate::run_agent::device::hub_files_and_terminal_properties::whole_output::read_events;
use crate::run_agent::device::tool_detail_properties::tool_detail_support::{
    MAXIMUM_INPUT_CHARACTERS, any_call_id, any_long_text, any_plain_text,
    any_relative_path, any_tool_name, claude_tool_use_line,
    inside_task_folder, is_capped_copy, read_single_claude_call,
    read_tool_uses,
};

fn any_text_input() -> impl Strategy<Value = Value> {
    vec(("[a-z_]{1,12}", any_plain_text()), 0..4).prop_map(|fields| {
        let mut input = Map::new();
        for (name, text) in fields {
            input.insert(name, json!(text));
        }
        Value::Object(input)
    })
}

proptest! {
    #[test]
    fn test_read_tool_call_property_keeps_the_call_id_and_tool_name(
        call_id in any_call_id(),
        tool_name in any_tool_name(),
        input in any_text_input(),
    ) {
        let line = claude_tool_use_line(Some(&call_id), &tool_name, &input);

        let call = read_single_claude_call(line)?;

        prop_assert_eq!(call.call_id, call_id);
        prop_assert_eq!(call.tool, tool_name);
    }

    #[test]
    fn test_read_tool_call_property_a_missing_id_gives_an_empty_call_id(
        tool_name in any_tool_name(),
        input in any_text_input(),
    ) {
        let line = claude_tool_use_line(None, &tool_name, &input);

        let call = read_single_claude_call(line)?;

        prop_assert_eq!(call.call_id, "");
    }

    #[test]
    fn test_read_input_text_property_bash_input_is_the_whole_command(
        command in any_plain_text(),
        description in any_plain_text(),
    ) {
        let input = json!({"command": command, "description": description});
        let line = claude_tool_use_line(Some("toolu_1"), "Bash", &input);

        let call = read_single_claude_call(line)?;

        prop_assert_eq!(call.input, command);
        prop_assert!(call.file_changes.is_empty());
    }

    #[test]
    fn test_read_input_text_property_other_inputs_are_pretty_json(
        tool_name in any_tool_name(),
        input in any_text_input(),
    ) {
        prop_assume!(tool_name != "Bash");
        let line = claude_tool_use_line(Some("toolu_1"), &tool_name, &input);

        let call = read_single_claude_call(line)?;

        let read_input: Value = serde_json::from_str(&call.input)
            .map_err(|error| TestCaseError::fail(error.to_string()))?;
        prop_assert_eq!(&read_input, &input);
        let has_fields = input.as_object().is_some_and(|fields| {
            !fields.is_empty()
        });
        prop_assert_eq!(call.input.contains("\n  \""), has_fields);
    }

    #[test]
    fn test_fit_tool_call_property_inputs_never_pass_the_cap(
        command in any_long_text(),
    ) {
        let input = json!({"command": command});
        let line = claude_tool_use_line(Some("toolu_1"), "Bash", &input);

        let call = read_single_claude_call(line)?;

        prop_assert!(call.input.chars().count() <= MAXIMUM_INPUT_CHARACTERS);
        prop_assert!(is_capped_copy(
            &call.input,
            &command,
            MAXIMUM_INPUT_CHARACTERS
        ));
    }

    #[test]
    fn test_fit_tool_call_property_task_paths_in_inputs_are_relative(
        relative_path in any_relative_path(),
        tool_name in prop_oneof![Just("Bash"), Just("Read"), Just("Grep")],
    ) {
        let command = format!("cd {} && cat x", inside_task_folder(""));
        let path = inside_task_folder(&relative_path);
        let input = if tool_name == "Bash" {
            json!({"command": command})
        } else {
            json!({"file_path": path, "pattern": "x"})
        };
        let line = claude_tool_use_line(Some("toolu_1"), tool_name, &input);

        let call = read_single_claude_call(line)?;

        prop_assert!(!call.input.contains("/home/agent/workspace"), "{}", call.input);
        if tool_name == "Bash" {
            prop_assert_eq!(call.input, "cd . && cat x");
        } else {
            let read_input: Value = serde_json::from_str(&call.input)
                .map_err(|error| TestCaseError::fail(error.to_string()))?;
            prop_assert_eq!(&read_input["file_path"], &json!(relative_path));
        }
    }

    #[test]
    fn test_use_tool_property_summary_is_the_one_line_description(
        relative_path in any_relative_path(),
        command in "[a-z][a-z0-9 ]{0,30}[a-z0-9]",
        second_line in "[a-z]{1,10}",
    ) {
        let edit = json!({"file_path": inside_task_folder(&relative_path)});
        let bash = json!({"command": format!("{command}\n{second_line}")});
        let lines = vec![
            claude_tool_use_line(Some("toolu_1"), "Edit", &edit),
            claude_tool_use_line(Some("toolu_2"), "Bash", &bash),
        ];

        let agent_events = read_events(AgentKind::ClaudeCode, &lines);
        let tool_uses = read_tool_uses(&agent_events);

        let descriptions: Vec<String> = tool_uses
            .iter()
            .map(|tool_use| tool_use.description.clone())
            .collect();
        let expected = vec![
            format!("Edited {}", relative_path.trim()),
            format!("Ran {command}"),
        ];
        prop_assert_eq!(descriptions, expected);
    }
}
