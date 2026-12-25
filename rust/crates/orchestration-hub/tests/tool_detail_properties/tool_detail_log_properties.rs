use orchestration_core::tool_activity::{FileChange, ToolCall, ToolOutput};
use orchestration_core::workflow::AgentKind;
use orchestration_hub::agent_event::{AgentEvent, ToolAnswer, ToolUse};
use orchestration_hub::agent_log::{
    AgentLogLine, describe_agent_event_log_lines, describe_agent_log_lines,
};
use proptest::collection::vec;
use proptest::prelude::*;
use serde_json::json;

use crate::agent_io_properties::log_support::build_tool_answer;
use crate::json_texts::join_words;
use crate::tool_detail_properties::tool_detail_support::{
    UNKNOWN_TOOL_FAILURE, any_call_id, any_plain_text,
    claude_tool_result_block, claude_tool_result_line, claude_tool_use_line,
    read_events,
};

const MAXIMUM_LOG_TEXT_CHARACTERS: usize = 120;
const SHORTENED_MARKER: char = '…';
const LARGEST_EVENT_COUNT: usize = 6;

fn any_file_change() -> impl Strategy<Value = FileChange> {
    (any_plain_text(), any_plain_text(), any_plain_text()).prop_map(
        |(path, old_text, new_text)| FileChange {
            path,
            old_text,
            new_text,
        },
    )
}

fn any_tool_use() -> impl Strategy<Value = ToolUse> {
    (
        "[A-Z][a-z]{1,8} [a-z/._]{1,30}",
        any_call_id(),
        any_plain_text(),
        vec(any_file_change(), 0..3),
    )
        .prop_map(|(description, call_id, input, file_changes)| ToolUse {
            description,
            call: ToolCall {
                call_id,
                tool: "Edit".to_owned(),
                input,
                file_changes,
            },
        })
}

fn any_tool_answer() -> impl Strategy<Value = ToolAnswer> {
    (any_call_id(), any::<String>(), any::<bool>()).prop_map(build_tool_answer)
}

fn any_agent_event() -> impl Strategy<Value = AgentEvent> {
    prop_oneof![
        any_tool_use().prop_map(AgentEvent::UsedTool),
        any_tool_answer().prop_map(AgentEvent::ToolAnswered),
        any::<String>().prop_map(AgentEvent::Said),
        any::<String>().prop_map(AgentEvent::ToolFailed),
        any::<String>().prop_map(AgentEvent::Failed),
        Just(AgentEvent::Finished),
    ]
}

fn describe_single_line(
    agent_event: AgentEvent,
) -> Result<AgentLogLine, TestCaseError> {
    let log_lines = describe_agent_event_log_lines(&[agent_event]);
    match log_lines.as_slice() {
        [log_line] => Ok(log_line.clone()),
        _ => Err(TestCaseError::fail(format!("{log_lines:?}"))),
    }
}

fn is_one_readable_line(text: &str) -> bool {
    let character_count = text.chars().count();
    !text.trim().is_empty()
        && !text.contains('\n')
        && character_count <= MAXIMUM_LOG_TEXT_CHARACTERS + 1
}

proptest! {
    #[test]
    fn test_describe_agent_event_property_tool_uses_keep_summary_and_call(
        tool_use in any_tool_use(),
    ) {
        let event = AgentEvent::UsedTool(tool_use.clone());

        let log_line = describe_single_line(event)?;

        let expected = AgentLogLine {
            text: tool_use.description,
            is_error: false,
            tool_call: Some(tool_use.call),
            tool_output: None,
        };
        prop_assert_eq!(log_line, expected);
    }

    #[test]
    fn test_describe_agent_event_property_tool_answers_carry_their_output(
        tool_answer in any_tool_answer(),
    ) {
        let event = AgentEvent::ToolAnswered(tool_answer.clone());

        let log_line = describe_single_line(event)?;

        prop_assert_eq!(log_line.tool_output, Some(tool_answer.output));
        prop_assert_eq!(log_line.tool_call, None);
        prop_assert_eq!(log_line.is_error, tool_answer.has_failed);
        let text = &log_line.text;
        prop_assert!(is_one_readable_line(text), "{}", text);
    }

    #[test]
    fn test_summarize_tool_output_property_shortens_the_output(
        words in vec("[a-zA-Z0-9.:]{1,12}", 1..30),
        line_breaks in vec(prop_oneof![Just(" "), Just("\n"), Just("\t")], 30),
        has_failed in any::<bool>(),
    ) {
        let mut text = String::new();
        for (word, line_break) in words.iter().zip(&line_breaks) {
            text.push_str(word);
            text.push_str(line_break);
        }
        let output = ToolOutput { call_id: "toolu_1".to_owned(), text,file_diffs: Vec::new(),
};
        let event = AgentEvent::ToolAnswered(ToolAnswer {
            output,
            has_failed,
        });

        let log_line = describe_single_line(event)?;

        let collapsed = words.join(" ");
        if collapsed.chars().count() <= MAXIMUM_LOG_TEXT_CHARACTERS {
            prop_assert_eq!(log_line.text, collapsed);
        } else {
            let kept = log_line.text.strip_suffix(SHORTENED_MARKER);
            let kept = kept.unwrap_or_default();
            prop_assert!(!kept.is_empty());
            prop_assert!(collapsed.starts_with(kept));
        }
    }

    #[test]
    fn test_summarize_tool_output_property_blank_failures_say_so(
        blank in "[ \n\t]{0,5}",
        call_id in any_call_id(),
    ) {
        let output = ToolOutput { call_id, text: blank,file_diffs: Vec::new(),
};
        let event = AgentEvent::ToolAnswered(ToolAnswer {
            output: output.clone(),
            has_failed: true,
        });

        let log_line = describe_single_line(event)?;

        let expected = AgentLogLine {
            text: UNKNOWN_TOOL_FAILURE.to_owned(),
            is_error: true,
            tool_call: None,
            tool_output: Some(output),
        };
        prop_assert_eq!(log_line, expected);
    }

    #[test]
    fn test_summarize_tool_output_property_json_outputs_keep_a_line(
        field in "[a-z]{1,8}",
        value in any_plain_text(),
        has_failed in any::<bool>(),
    ) {
        let text = json!({field: value}).to_string();
        let output = ToolOutput { call_id: "toolu_1".to_owned(), text,file_diffs: Vec::new(),
};
        let event = AgentEvent::ToolAnswered(ToolAnswer {
            output: output.clone(),
            has_failed,
        });

        let log_line = describe_single_line(event)?;

        prop_assert_eq!(log_line.tool_output, Some(output));
        prop_assert!(is_one_readable_line(&log_line.text));
        prop_assert!(!log_line.text.starts_with('{'), "{}", log_line.text);
    }

    #[test]
    fn test_describe_agent_event_log_lines_property_never_carry_both_details(
        agent_events in vec(any_agent_event(), 0..LARGEST_EVENT_COUNT),
    ) {
        let log_lines = describe_agent_event_log_lines(&agent_events);

        for log_line in &log_lines {
            let carries_both =
                log_line.tool_call.is_some() && log_line.tool_output.is_some();
            prop_assert!(!carries_both);
        }
        let detail_count = log_lines
            .iter()
            .filter(|log_line| {
                log_line.tool_call.is_some() || log_line.tool_output.is_some()
            })
            .count();
        let tool_event_count = agent_events
            .iter()
            .filter(|agent_event| {
                matches!(
                    agent_event,
                    AgentEvent::UsedTool(_) | AgentEvent::ToolAnswered(_)
                )
            })
            .count();
        prop_assert_eq!(detail_count, tool_event_count);
    }

    #[test]
    fn test_describe_agent_log_lines_property_claude_calls_pair_with_outputs(
        call_id in "toolu_[a-zA-Z0-9]{1,20}",
        command in "[a-z][a-z0-9 ]{0,20}[a-z]",
        output in "[a-z][a-z0-9 ]{0,20}[a-z]",
        is_error in any::<bool>(),
    ) {
        let input = json!({"command": command});
        let block = claude_tool_result_block(
            Some(&call_id),
            &json!(output),
            &json!(is_error),
        );
        let lines = vec![
            claude_tool_use_line(Some(&call_id), "Bash", &input),
            claude_tool_result_line(&[block]),
        ];

        let mut log_lines = Vec::new();
        for line in &lines {
            let single_line = std::slice::from_ref(line);
            let line_events = read_events(AgentKind::ClaudeCode, single_line);
            log_lines.extend(describe_agent_log_lines(line, &line_events));
        }

        let expected = vec![
            AgentLogLine {
                text: format!("Ran {command}"),
                is_error: false,
                tool_call: Some(ToolCall {
                    call_id: call_id.clone(),
                    tool: "Bash".to_owned(),
                    input: command.clone(),
                    file_changes: Vec::new(),
                }),
                tool_output: None,
            },
            AgentLogLine {
                text: join_words(&output),
                is_error,
                tool_call: None,
                tool_output: Some(ToolOutput {
                    call_id,
                    text: output.clone(),
                file_diffs: Vec::new(),
}),
            },
        ];
        prop_assert_eq!(log_lines, expected);
    }
}
