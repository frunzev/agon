use orchestration_core::workflow::AgentKind;
use orchestration_hub::agent_event::AgentEvent;
use orchestration_hub::workspace_mounts::CONTAINER_WORKSPACE_DIRECTORY;
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::agent_streams::gemini_lines::tool_use_line;
use crate::agent_streams::stream_support::{
    any_relative_path, any_tool_detail, read_container_events,
    strip_tool_calls, used_tool,
};
use crate::text_and_worktree_properties::tool_events::claude_tool_line;

type WriteToolLine = fn(&str, &Value) -> String;
type SearchTool = (AgentKind, WriteToolLine, &'static str, &'static str);

const SEARCH_TOOLS: [SearchTool; 2] = [
    (AgentKind::ClaudeCode, claude_tool_line, "Grep", "path"),
    (
        AgentKind::GeminiCli,
        tool_use_line,
        "grep_search",
        "dir_path",
    ),
];

fn describe_searches(pattern: &str, place: &str) -> Vec<AgentEvent> {
    let mut agent_events = Vec::new();
    for (agent, write_tool_line, tool_name, place_field) in SEARCH_TOOLS {
        let input = json!({"pattern": pattern, place_field: place});
        let lines = vec![write_tool_line(tool_name, &input)];
        agent_events.extend(read_container_events(agent, &lines));
    }
    strip_tool_calls(agent_events)
}

proptest! {
    #[test]
    fn test_describe_tool_use_property_searches_name_their_place(
        pattern in any_tool_detail(),
        later_line in "[a-z]{1,10}",
        place in any_relative_path(),
    ) {
        let given_pattern = format!("{pattern}\n{later_line}");
        let given_place = format!("{CONTAINER_WORKSPACE_DIRECTORY}/{place}");

        let agent_events = describe_searches(&given_pattern, &given_place);

        let expected = used_tool(&format!("Searched {place} for {pattern}"));
        prop_assert_eq!(agent_events, vec![expected; SEARCH_TOOLS.len()]);
    }

    #[test]
    fn test_find_search_place_property_the_whole_folder_is_not_named(
        pattern in any_tool_detail(),
        ending in "/{0,3}",
        blank in "[ \t\n]{0,4}",
    ) {
        let whole_folder = format!("{CONTAINER_WORKSPACE_DIRECTORY}{ending}");
        let expected = used_tool(&format!("Searched for {pattern}"));

        for place in [whole_folder.as_str(), ".", blank.as_str()] {
            let agent_events = describe_searches(&pattern, place);

            prop_assert_eq!(
                agent_events,
                vec![expected.clone(); SEARCH_TOOLS.len()]
            );
        }
    }

    #[test]
    fn test_describe_tool_use_property_blank_searches_name_the_tool(
        blank_pattern in "[ \t\n]{0,4}",
        place in any_relative_path(),
    ) {
        let agent_events = describe_searches(&blank_pattern, &place);

        let expected =
            vec![used_tool("Used Grep"), used_tool("Used grep_search")];
        prop_assert_eq!(agent_events, expected);
    }
}
