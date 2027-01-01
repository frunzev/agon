use agon_modules::agents::AgentEvent;
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::support::claude_lines::{any_detail, assistant_line, parse_claude};
use crate::support::temporary_paths::temporary_path;

type KnownTool = (&'static str, &'static str, &'static str);

const MAXIMUM_DETAIL_CHARACTERS: usize = 100;

const FILE_TOOLS: [KnownTool; 5] = [
    ("Edit", "file_path", "Edited"),
    ("MultiEdit", "file_path", "Edited"),
    ("NotebookEdit", "notebook_path", "Edited"),
    ("Write", "file_path", "Wrote"),
    ("Read", "file_path", "Read"),
];

const TEXT_TOOLS: [KnownTool; 5] = [
    ("Bash", "command", "Ran"),
    ("Grep", "pattern", "Searched for"),
    ("Glob", "pattern", "Looked for files matching"),
    ("WebFetch", "url", "Fetched"),
    ("WebSearch", "query", "Searched the web for"),
];

fn known_tools() -> Vec<KnownTool> {
    let mut tools = FILE_TOOLS.to_vec();
    tools.extend(TEXT_TOOLS);
    tools
}

fn any_known_tool() -> impl Strategy<Value = KnownTool> {
    proptest::sample::select(known_tools())
}

fn any_file_tool() -> impl Strategy<Value = KnownTool> {
    proptest::sample::select(FILE_TOOLS.to_vec())
}

fn any_text_tool() -> impl Strategy<Value = KnownTool> {
    proptest::sample::select(TEXT_TOOLS.to_vec())
}

fn any_relative_path() -> impl Strategy<Value = String> {
    "[a-zA-Z0-9_.-]{1,12}(/[a-zA-Z0-9_.-]{1,12}){0,4}"
        .prop_filter("the path stays inside the workspace", |path| {
            !path.split('/').any(|part| part == ".." || part == ".")
        })
}

fn any_temporary_path(
    pattern_inside_temporary_folder: &'static str,
) -> impl Strategy<Value = String> {
    pattern_inside_temporary_folder.prop_map(|inside| temporary_path(&inside))
}

fn any_path_outside_the_workspace() -> impl Strategy<Value = String> {
    prop_oneof![
        "/workspaces/[a-z]{1,8}",
        "/home/agent/workspace/\\.\\./[a-z]{1,8}",
        any_temporary_path("workspace/[a-z]{1,8}"),
        any_temporary_path("[a-z]{1,8}(/[a-z.]{1,8}){0,3}"),
        "workspace/[a-z]{1,8}",
    ]
    .prop_filter("the path is short enough to stay whole", |path| {
        path.chars().count() <= MAXIMUM_DETAIL_CHARACTERS
    })
}

fn tool_use_line(tool: &str, input: &Value) -> String {
    assistant_line(&json!([
        {"type": "tool_use", "id": "toolu_01", "name": tool, "input": input}
    ]))
}

fn used_tool(description: &str) -> Vec<String> {
    vec![description.to_string()]
}

fn read_descriptions(events: &[AgentEvent]) -> Vec<String> {
    let mut descriptions = Vec::new();
    for event in events {
        let description = match event {
            AgentEvent::UsedTool(tool_use) => tool_use.description.clone(),
            other_event => format!("{other_event:?}"),
        };
        descriptions.push(description);
    }
    descriptions
}

fn read_single_description(
    events: &[AgentEvent],
) -> Result<String, TestCaseError> {
    match events {
        [AgentEvent::UsedTool(tool_use)] => Ok(tool_use.description.clone()),
        _ => Err(TestCaseError::fail("expected one tool event")),
    }
}

proptest! {
    #[test]
    fn test_parse_agent_line_property_known_tools_are_described(
        (tool, field, verb) in any_known_tool(),
        detail in any_detail(),
    ) {
        prop_assume!(!detail.contains("/home/agent/workspace"));
        let line = tool_use_line(tool, &json!({ field: detail }));

        let events = parse_claude(&line);

        let expected = used_tool(&format!("{verb} {detail}"));
        prop_assert_eq!(read_descriptions(&events), expected);
    }

    #[test]
    fn test_parse_agent_line_property_workspace_paths_become_relative(
        (tool, field, verb) in any_file_tool(),
        relative_path in any_relative_path(),
    ) {
        let path = format!("/home/agent/workspace/{relative_path}");
        let line = tool_use_line(tool, &json!({ field: path }));

        let events = parse_claude(&line);

        let expected = used_tool(&format!("{verb} {relative_path}"));
        prop_assert_eq!(read_descriptions(&events), expected);
    }

    #[test]
    fn test_parse_agent_line_property_outside_paths_stay_as_given(
        (tool, field, verb) in any_file_tool(),
        path in any_path_outside_the_workspace(),
    ) {
        let line = tool_use_line(tool, &json!({ field: path }));

        let events = parse_claude(&line);

        let expected = used_tool(&format!("{verb} {path}"));
        prop_assert_eq!(read_descriptions(&events), expected);
    }

    #[test]
    fn test_parse_agent_line_property_text_details_lose_workspace_prefix(
        (tool, field, verb) in any_text_tool(),
        relative_path in any_relative_path(),
    ) {
        let detail = format!("/home/agent/workspace/{relative_path}");
        let line = tool_use_line(tool, &json!({ field: detail }));

        let events = parse_claude(&line);

        let expected = used_tool(&format!("{verb} {relative_path}"));
        prop_assert_eq!(read_descriptions(&events), expected);
    }

    #[test]
    fn test_parse_agent_line_property_the_workspace_itself_is_a_dot(
        (tool, field, verb) in any_known_tool(),
        ending in prop_oneof![Just(""), Just("/"), Just("//")],
    ) {
        let detail = format!("/home/agent/workspace{ending}");
        let line = tool_use_line(tool, &json!({ field: detail }));

        let events = parse_claude(&line);

        let expected = used_tool(&format!("{verb} ."));
        prop_assert_eq!(read_descriptions(&events), expected);
    }

    #[test]
    fn test_parse_agent_line_property_only_the_first_line_is_described(
        lines in proptest::collection::vec("[a-z][a-z ]{0,20}[a-z]", 2..5),
    ) {
        let command = lines.join("\n");
        let line = tool_use_line("Bash", &json!({"command": command}));

        let events = parse_claude(&line);

        let expected = used_tool(&format!("Ran {}", lines[0]));
        prop_assert_eq!(read_descriptions(&events), expected);
    }

    #[test]
    fn test_parse_agent_line_property_long_text_details_keep_their_start(
        (tool, field, verb) in any_text_tool(),
        detail in "[a-z][a-z /]{120,300}[a-z]",
    ) {
        let line = tool_use_line(tool, &json!({ field: detail }));

        let events = parse_claude(&line);

        let description = read_single_description(&events)?;
        let prefix = format!("{verb} ");
        let shortened = description
            .strip_prefix(&prefix)
            .and_then(|rest| rest.strip_suffix('…'))
            .unwrap_or_default();
        let shortened_length = shortened.chars().count();
        prop_assert!(!shortened.is_empty());
        prop_assert!(shortened_length <= MAXIMUM_DETAIL_CHARACTERS);
        prop_assert!(detail.starts_with(shortened));
    }

    #[test]
    fn test_parse_agent_line_property_long_paths_keep_their_end(
        (tool, field, verb) in any_file_tool(),
        path in "[a-z][a-z /]{120,300}[a-z]",
    ) {
        let line = tool_use_line(tool, &json!({ field: path }));

        let events = parse_claude(&line);

        let description = read_single_description(&events)?;
        let prefix = format!("{verb} …");
        let shortened = description.strip_prefix(&prefix).unwrap_or_default();
        let shortened_length = shortened.chars().count();
        prop_assert!(!shortened.is_empty());
        prop_assert!(shortened_length <= MAXIMUM_DETAIL_CHARACTERS);
        prop_assert!(path.ends_with(shortened));
    }

    #[test]
    fn test_parse_agent_line_property_other_tools_are_named(
        tool in "[a-zA-Z_][a-zA-Z0-9_]{0,30}",
        input in prop_oneof![Just(json!({})), Just(json!({"x": 1}))],
    ) {
        let known_names: Vec<&str> =
            known_tools().iter().map(|(name, _, _)| *name).collect();
        prop_assume!(!known_names.contains(&tool.as_str()));

        let events = parse_claude(&tool_use_line(&tool, &input));

        let expected = used_tool(&format!("Used {tool}"));
        prop_assert_eq!(read_descriptions(&events), expected);
    }

    #[test]
    fn test_parse_agent_line_property_known_tool_without_detail_is_named(
        (tool, _field, _verb) in any_known_tool(),
    ) {
        let events = parse_claude(&tool_use_line(tool, &json!({})));

        let expected = used_tool(&format!("Used {tool}"));
        prop_assert_eq!(read_descriptions(&events), expected);
    }
}
