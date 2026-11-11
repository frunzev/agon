use orchestration_core::tool_activity::{ToolCall, ToolOutput};
use orchestration_core::workflow::AgentKind;
use proptest::collection::vec;
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::event_queries::{chat_texts, log_lines};
use crate::speech_relay_properties::speech_relay_support::{
    SAID_PREFIX, STEP_NAME, relay_until_output_ends,
};
use crate::support::to_case_error;

const RELAY_CASES: u32 = 32;
const LARGEST_CALL_COUNT: usize = 4;

#[derive(Clone, Debug)]
struct ShellCall {
    call_id: String,
    command: String,
    output: String,
    has_failed: bool,
}

fn any_shell_call() -> impl Strategy<Value = ShellCall> {
    (
        "toolu_[a-zA-Z0-9]{1,20}",
        "[a-z][a-z0-9 ]{0,20}[a-z0-9]",
        "[a-zA-Z][a-zA-Z0-9.:]{0,10}( [a-zA-Z0-9.:]{1,10}){0,3}",
        any::<bool>(),
    )
        .prop_map(|(call_id, command, output, has_failed)| ShellCall {
            call_id,
            command,
            output,
            has_failed,
        })
}

fn claude_line(message_type: &str, content: &Value) -> String {
    json!({
        "type": message_type,
        "message": {"role": message_type, "content": content},
    })
    .to_string()
}

fn build_call_lines(shell_calls: &[ShellCall]) -> Vec<String> {
    let mut lines = Vec::new();
    for shell_call in shell_calls {
        let tool_use = json!({
            "type": "tool_use",
            "id": shell_call.call_id,
            "name": "Bash",
            "input": {"command": shell_call.command},
        });
        let tool_result = json!({
            "type": "tool_result",
            "tool_use_id": shell_call.call_id,
            "content": shell_call.output,
            "is_error": shell_call.has_failed,
        });
        lines.push(claude_line("assistant", &json!([tool_use])));
        lines.push(claude_line("user", &json!([tool_result])));
    }
    lines
}

fn expected_log_lines(shell_calls: &[ShellCall]) -> Vec<(String, bool)> {
    let mut texts = Vec::new();
    for shell_call in shell_calls {
        texts.push((format!("Ran {}", shell_call.command), false));
        texts.push((shell_call.output.clone(), shell_call.has_failed));
    }
    texts
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(RELAY_CASES))]

    #[test]
    fn test_describe_relayed_events_property_log_lines_carry_tool_details(
        shell_calls in vec(any_shell_call(), 0..LARGEST_CALL_COUNT),
    ) {
        let lines = build_call_lines(&shell_calls);

        let (_ending, events) =
            relay_until_output_ends(AgentKind::ClaudeCode, &lines)
                .map_err(to_case_error)?;

        let shown_lines = log_lines(&events);
        prop_assert_eq!(shown_lines.len(), shell_calls.len() * 2);
        let pairs = shown_lines.chunks(2).zip(&shell_calls);
        for (call_and_output, shell_call) in pairs {
            let expected_call = ToolCall {
                call_id: shell_call.call_id.clone(),
                tool: "Bash".to_owned(),
                input: shell_call.command.clone(),
                file_changes: Vec::new(),
            };
            let expected_output = ToolOutput {
                call_id: shell_call.call_id.clone(),
                text: shell_call.output.clone(),
            };
            let shown_call = &call_and_output[0].tool_call;
            prop_assert_eq!(shown_call, &Some(expected_call));
            prop_assert_eq!(&call_and_output[0].tool_output, &None);
            prop_assert_eq!(&call_and_output[1].tool_call, &None);
            prop_assert_eq!(
                &call_and_output[1].tool_output,
                &Some(expected_output)
            );
        }
    }

    #[test]
    fn test_describe_relayed_events_property_summaries_stay_one_line(
        shell_calls in vec(any_shell_call(), 0..LARGEST_CALL_COUNT),
    ) {
        let lines = build_call_lines(&shell_calls);

        let (_ending, events) =
            relay_until_output_ends(AgentKind::ClaudeCode, &lines)
                .map_err(to_case_error)?;

        let shown: Vec<(String, bool)> = log_lines(&events)
            .into_iter()
            .map(|log_line| (log_line.text, log_line.is_error))
            .collect();
        prop_assert_eq!(shown, expected_log_lines(&shell_calls));
        for log_line in log_lines(&events) {
            prop_assert_eq!(log_line.step_name, STEP_NAME);
        }
    }

    #[test]
    fn test_describe_relayed_events_property_chat_gets_only_summaries(
        shell_calls in vec(any_shell_call(), 0..LARGEST_CALL_COUNT),
    ) {
        let lines = build_call_lines(&shell_calls);

        let (_ending, events) =
            relay_until_output_ends(AgentKind::ClaudeCode, &lines)
                .map_err(to_case_error)?;

        let expected: Vec<String> = shell_calls
            .iter()
            .map(|shell_call| format!("Ran {}", shell_call.command))
            .collect();
        prop_assert_eq!(chat_texts(&events), expected);
    }

    #[test]
    fn test_describe_relayed_events_property_lines_never_carry_both(
        shell_calls in vec(any_shell_call(), 0..LARGEST_CALL_COUNT),
        printed_lines in vec("[a-zA-Z][a-zA-Z0-9 .:]{0,20}", 0..3),
    ) {
        let mut lines = printed_lines.clone();
        lines.extend(build_call_lines(&shell_calls));

        let (_ending, events) =
            relay_until_output_ends(AgentKind::ClaudeCode, &lines)
                .map_err(to_case_error)?;

        for log_line in log_lines(&events) {
            let carries_both =
                log_line.tool_call.is_some() && log_line.tool_output.is_some();
            prop_assert!(!carries_both);
        }
    }

    #[test]
    fn test_describe_relayed_events_property_speech_reaches_the_log_whole(
        paragraphs in vec("[a-zA-Z][a-zA-Z0-9 .,:!?é中]{0,60}[a-z.]", 1..5),
    ) {
        let speech = paragraphs.join("\n\n");
        let said = json!([{"type": "text", "text": speech}]);
        let lines = vec![claude_line("assistant", &said)];

        let (_ending, events) =
            relay_until_output_ends(AgentKind::ClaudeCode, &lines)
                .map_err(to_case_error)?;

        let texts: Vec<String> = log_lines(&events)
            .into_iter()
            .map(|log_line| log_line.text)
            .collect();
        prop_assert_eq!(texts, vec![format!("{SAID_PREFIX}{speech}")]);
        prop_assert_eq!(chat_texts(&events), vec![speech]);
    }
}
