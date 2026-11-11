use orchestration_core::workflow::AgentKind;
use orchestration_hub::agent_event::ToolAnswer;
use proptest::collection::vec;
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::tool_detail_properties::tool_detail_support::{
    MAXIMUM_OUTPUT_CHARACTERS, any_call_id, any_long_text, any_plain_text,
    any_relative_path, claude_tool_result_block, claude_tool_result_line,
    inside_task_folder, is_capped_copy, read_events, read_tool_answers,
};

const LARGEST_BLOCK_COUNT: usize = 5;

#[derive(Clone, Debug)]
enum ResultContent {
    Plain(String),
    TextParts(Vec<String>),
}

fn any_result_content() -> impl Strategy<Value = ResultContent> {
    prop_oneof![
        any_plain_text().prop_map(ResultContent::Plain),
        vec(any_plain_text(), 0..4).prop_map(ResultContent::TextParts),
    ]
}

fn render_content(content: &ResultContent) -> Value {
    match content {
        ResultContent::Plain(text) => json!(text),
        ResultContent::TextParts(texts) => {
            let mut parts = Vec::new();
            for text in texts {
                parts.push(json!({"type": "text", "text": text}));
                parts.push(json!({"type": "image", "source": {}}));
            }
            Value::Array(parts)
        }
    }
}

fn expected_text(content: &ResultContent) -> String {
    match content {
        ResultContent::Plain(text) => text.clone(),
        ResultContent::TextParts(texts) => texts.join("\n"),
    }
}

fn any_is_error() -> impl Strategy<Value = Value> {
    prop_oneof![
        Just(json!(true)),
        Just(json!(false)),
        Just(Value::Null),
        Just(json!("true")),
        Just(json!(1)),
    ]
}

fn read_claude_answers(line: &str) -> Vec<ToolAnswer> {
    let lines = vec![line.to_owned()];
    read_tool_answers(&read_events(AgentKind::ClaudeCode, &lines))
}

proptest! {
    #[test]
    fn test_describe_tool_results_property_every_result_answers_its_call(
        results in vec(
            (any_call_id(), any_result_content(), any_is_error()),
            0..LARGEST_BLOCK_COUNT,
        ),
    ) {
        let mut blocks = Vec::new();
        for (call_id, content, is_error) in &results {
            let rendered = render_content(content);
            blocks.push(claude_tool_result_block(
                Some(call_id),
                &rendered,
                is_error,
            ));
        }

        let answers = read_claude_answers(&claude_tool_result_line(&blocks));

        prop_assert_eq!(answers.len(), results.len());
        for (answer, (call_id, content, _)) in answers.iter().zip(&results) {
            prop_assert_eq!(&answer.output.call_id, call_id);
            prop_assert_eq!(&answer.output.text, &expected_text(content));
        }
    }

    #[test]
    fn test_describe_tool_results_property_failure_follows_the_error_flag(
        content in any_result_content(),
        is_error in any_is_error(),
    ) {
        let block = claude_tool_result_block(
            Some("toolu_1"),
            &render_content(&content),
            &is_error,
        );

        let answers = read_claude_answers(&claude_tool_result_line(&[block]));

        let [answer] = answers.as_slice() else {
            return Err(TestCaseError::fail(format!("{answers:?}")));
        };
        prop_assert_eq!(answer.has_failed, is_error == json!(true));
    }

    #[test]
    fn test_describe_tool_results_property_missing_id_gives_an_empty_id(
        content in any_result_content(),
        is_error in any_is_error(),
    ) {
        let rendered = render_content(&content);
        let block = claude_tool_result_block(None, &rendered, &is_error);

        let answers = read_claude_answers(&claude_tool_result_line(&[block]));

        let call_ids: Vec<&str> = answers
            .iter()
            .map(|answer| answer.output.call_id.as_str())
            .collect();
        prop_assert_eq!(call_ids, vec![""]);
    }

    #[test]
    fn test_fit_tool_output_property_output_never_passes_the_cap(
        text in any_long_text(),
        is_error in any_is_error(),
    ) {
        let block =
            claude_tool_result_block(Some("toolu_1"), &json!(text), &is_error);

        let answers = read_claude_answers(&claude_tool_result_line(&[block]));

        let [answer] = answers.as_slice() else {
            return Err(TestCaseError::fail("expected one answer"));
        };
        let shown = &answer.output.text;
        prop_assert!(shown.chars().count() <= MAXIMUM_OUTPUT_CHARACTERS);
        prop_assert!(is_capped_copy(shown, &text, MAXIMUM_OUTPUT_CHARACTERS));
    }

    #[test]
    fn test_read_result_text_property_terminal_codes_are_stripped(
        words in vec("[a-z]{1,8}", 1..5),
        color in "[0-9]{1,2}",
    ) {
        let colored: Vec<String> = words
            .iter()
            .map(|word| format!("\u{1b}[{color}m{word}\u{1b}[0m"))
            .collect();
        let block = claude_tool_result_block(
            Some("toolu_1"),
            &json!(colored.join(" ")),
            &json!(true),
        );

        let answers = read_claude_answers(&claude_tool_result_line(&[block]));

        let texts: Vec<&str> = answers
            .iter()
            .map(|answer| answer.output.text.as_str())
            .collect();
        let plain_text = words.join(" ");
        prop_assert_eq!(texts, vec![plain_text.as_str()]);
    }

    #[test]
    fn test_read_result_text_property_unreadable_content_gives_empty_text(
        content in prop_oneof![
            Just(Value::Null),
            any::<i64>().prop_map(|number| json!(number)),
            any_plain_text().prop_map(|text| json!({"text": text})),
        ],
    ) {
        let block =
            claude_tool_result_block(Some("toolu_1"), &content, &json!(true));

        let answers = read_claude_answers(&claude_tool_result_line(&[block]));

        let texts: Vec<&str> = answers
            .iter()
            .map(|answer| answer.output.text.as_str())
            .collect();
        prop_assert_eq!(texts, vec![""]);
    }

    #[test]
    fn test_describe_tool_results_property_other_blocks_give_nothing(
        block_type in "[a-z_]{1,12}",
        text in any_plain_text(),
    ) {
        prop_assume!(block_type != "tool_result");
        let block = json!({
            "type": block_type,
            "tool_use_id": "toolu_1",
            "content": text,
            "is_error": true,
        });

        let answers = read_claude_answers(&claude_tool_result_line(&[block]));

        prop_assert!(answers.is_empty());
    }

    #[test]
    fn test_fit_tool_output_property_task_folder_paths_are_relative(
        relative_path in any_relative_path(),
        message in "[a-z][a-z ]{0,20}[a-z]",
    ) {
        let path = inside_task_folder(&relative_path);
        let output = format!("{path}: {message}\n  at {path}:12");
        let block = claude_tool_result_block(
            Some("toolu_1"),
            &json!(output),
            &json!(true),
        );

        let answers = read_claude_answers(&claude_tool_result_line(&[block]));

        let texts: Vec<String> = answers
            .iter()
            .map(|answer| answer.output.text.clone())
            .collect();
        let expected =
            format!("{relative_path}: {message}\n  at {relative_path}:12");
        prop_assert_eq!(texts, vec![expected]);
    }

    #[test]
    fn test_fit_tool_output_property_outside_paths_stay_unchanged(
        name in "[a-z]{1,8}",
        outside_path in prop_oneof![
            "/workspaces/[a-z]{1,8}",
            "/tmp/[a-z]{1,8}/workspace/[a-z]{1,8}",
            "/workspace/\\.\\./[a-z]{1,8}",
        ],
    ) {
        let output = format!("{name}: {outside_path}");
        let block = claude_tool_result_block(
            Some("toolu_1"),
            &json!(output),
            &json!(false),
        );

        let answers = read_claude_answers(&claude_tool_result_line(&[block]));

        let texts: Vec<&str> = answers
            .iter()
            .map(|answer| answer.output.text.as_str())
            .collect();
        prop_assert_eq!(texts, vec![output.as_str()]);
    }
}
