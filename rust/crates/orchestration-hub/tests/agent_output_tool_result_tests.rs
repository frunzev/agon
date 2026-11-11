mod agent_reading;

#[allow(dead_code)]
mod claude_tool_results;

use agent_reading::parse_agent_line;
use claude_tool_results::{
    ToolOutcome, any_tool_result_content, render_tool_result_content,
    tool_result_line, user_line,
};
use orchestration_core::workflow::AgentKind;
use orchestration_hub::agent_event::{AgentEvent, ToolAnswer};
use proptest::prelude::*;
use serde_json::{Value, json};

const CALL_ID: &str = "toolu_01";

fn parse_claude(line: &str) -> Vec<AgentEvent> {
    parse_agent_line(AgentKind::ClaudeCode, line)
}

fn read_answers(agent_events: &[AgentEvent]) -> Vec<ToolAnswer> {
    let mut answers = Vec::new();
    for agent_event in agent_events {
        if let AgentEvent::ToolAnswered(answer) = agent_event {
            answers.push(answer.clone());
        }
    }
    answers
}

proptest! {
    #[test]
    fn test_parse_agent_line_property_every_tool_result_is_answered(
        results in proptest::collection::vec(
            (proptest::option::of(any::<bool>()), any_tool_result_content()),
            0..5,
        ),
    ) {
        let mut blocks = Vec::new();
        let mut expected_failures = Vec::new();
        for (is_error, content) in &results {
            let mut block = json!({
                "type": "tool_result",
                "tool_use_id": CALL_ID,
                "content": render_tool_result_content(content),
            });
            if let Some(is_error) = is_error {
                block["is_error"] = json!(is_error);
            }
            blocks.push(block);
            expected_failures.push(*is_error == Some(true));
        }

        let events = parse_claude(&user_line(&Value::Array(blocks)));

        let answers = read_answers(&events);
        prop_assert_eq!(answers.len(), events.len());
        let failures: Vec<bool> =
            answers.iter().map(|answer| answer.has_failed).collect();
        prop_assert_eq!(failures, expected_failures);
        for answer in &answers {
            prop_assert_eq!(&answer.output.call_id, CALL_ID);
        }
    }

    #[test]
    fn test_parse_agent_line_property_outcome_changes_only_the_failure(
        content in any_tool_result_content(),
    ) {
        let failed =
            parse_claude(&tool_result_line(&content, ToolOutcome::Failed));
        let succeeded =
            parse_claude(&tool_result_line(&content, ToolOutcome::Succeeded));

        let failed_answers = read_answers(&failed);
        let succeeded_answers = read_answers(&succeeded);
        prop_assert_eq!(failed_answers.len(), 1);
        prop_assert_eq!(succeeded_answers.len(), 1);
        prop_assert!(failed_answers[0].has_failed);
        prop_assert!(!succeeded_answers[0].has_failed);
        prop_assert_eq!(
            &failed_answers[0].output,
            &succeeded_answers[0].output
        );
    }

    #[test]
    fn test_parse_agent_line_property_user_prompts_give_nothing(
        prompt in any::<String>(),
    ) {
        let events = parse_claude(&user_line(&json!(prompt)));

        prop_assert_eq!(events, Vec::new());
    }

    #[test]
    fn test_parse_agent_line_property_other_user_blocks_give_nothing(
        block_type in "[a-z_]{1,12}".prop_filter(
            "not a tool result",
            |name| name != "tool_result",
        ),
        text in any::<String>(),
    ) {
        let block =
            json!({"type": block_type, "text": text, "is_error": true});

        let events = parse_claude(&user_line(&Value::Array(vec![block])));

        prop_assert_eq!(events, Vec::new());
    }
}
