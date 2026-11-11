use orchestration_core::workflow::AgentKind;
use orchestration_hub::agent_event::ToolAnswer;
use proptest::collection::vec;
use proptest::prelude::*;
use serde_json::json;

use crate::agent_streams::codex_lines::{any_finished_status, completed_line};
use crate::tool_detail_properties::tool_detail_support::{
    MAXIMUM_OUTPUT_CHARACTERS, any_call_id, any_long_text, any_plain_text,
    codex_command_item, is_capped_copy, read_events, read_tool_answers,
};

const FAILED_STATUSES: [&str; 2] = ["failed", "declined"];

fn read_codex_answers(lines: &[String]) -> Vec<ToolAnswer> {
    read_tool_answers(&read_events(AgentKind::Codex, lines))
}

proptest! {
    #[test]
    fn test_answer_tool_call_property_output_answers_the_call(
        item_id in any_call_id(),
        status in any_finished_status(),
        output in any_plain_text(),
    ) {
        let item = codex_command_item(&item_id, "ls", status, &output);

        let answers = read_codex_answers(&[completed_line(&item)]);

        let [answer] = answers.as_slice() else {
            return Err(TestCaseError::fail(format!("{answers:?}")));
        };
        prop_assert_eq!(&answer.output.call_id, &item_id);
        prop_assert_eq!(&answer.output.text, &output);
        prop_assert_eq!(answer.has_failed, FAILED_STATUSES.contains(&status));
    }

    #[test]
    fn test_shorten_within_characters_property_outputs_stay_in_cap(
        output in any_long_text(),
        status in any_finished_status(),
    ) {
        let item = codex_command_item("item_1", "ls", status, &output);

        let answers = read_codex_answers(&[completed_line(&item)]);

        let [answer] = answers.as_slice() else {
            return Err(TestCaseError::fail("expected one answer"));
        };
        prop_assert!(is_capped_copy(
            &answer.output.text,
            &output,
            MAXIMUM_OUTPUT_CHARACTERS
        ));
    }

    #[test]
    fn test_read_mcp_answer_text_property_errors_win_over_results(
        item_id in any_call_id(),
        status in any_finished_status(),
        message in any_plain_text(),
        result_text in any_plain_text(),
    ) {
        let has_failed = FAILED_STATUSES.contains(&status);
        let error = has_failed.then(|| json!({"message": message}));
        let item = json!({
            "id": item_id,
            "type": "mcp_tool_call",
            "server": "github",
            "tool": "list_issues",
            "arguments": {},
            "result": {"content": [{"type": "text", "text": result_text}]},
            "error": error,
            "status": status,
        });

        let answers = read_codex_answers(&[completed_line(&item)]);

        let shows_message = has_failed && !message.trim().is_empty();
        let expected_text = if shows_message {
            &message
        } else {
            &result_text
        };
        let [answer] = answers.as_slice() else {
            return Err(TestCaseError::fail(format!("{answers:?}")));
        };
        prop_assert_eq!(&answer.output.call_id, &item_id);
        prop_assert_eq!(&answer.output.text, expected_text);
        prop_assert_eq!(answer.has_failed, has_failed);
    }

    #[test]
    fn test_read_mcp_answer_text_property_blank_errors_show_the_result(
        blank_message in "[ \t\n]{0,4}",
        result_texts in vec(any_plain_text(), 0..3),
    ) {
        let mut content = Vec::new();
        for text in &result_texts {
            content.push(json!({"type": "text", "text": text}));
        }
        let item = json!({
            "id": "item_1",
            "type": "mcp_tool_call",
            "tool": "list_issues",
            "result": {"content": content},
            "error": {"message": blank_message},
            "status": "failed",
        });

        let answers = read_codex_answers(&[completed_line(&item)]);

        let texts: Vec<&str> = answers
            .iter()
            .map(|answer| answer.output.text.as_str())
            .collect();
        let joined = result_texts.join("\n");
        prop_assert_eq!(texts, vec![joined.as_str()]);
    }
}
