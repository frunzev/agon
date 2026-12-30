use agon_modules::agents::{AgentEvent, ToolAnswer};
use proptest::collection::vec;
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::run_agent::device::claude_tool_results::{
    ToolOutcome, ToolResultContent, any_is_error, render_tool_result_content,
    tool_result_line, user_line,
};
use crate::support::agent_streams::stream_support::answered_tool;
use crate::support::claude_lines::parse_claude;

const LARGEST_BLOCK_COUNT: usize = 6;
const CALL_ID: &str = "toolu_01";
const UNREADABLE_PICTURE: &str =
    "A picture is not shown: it is not a PNG, JPEG, GIF or WebP";

#[derive(Clone, Debug)]
struct ResultBlock {
    block_type: &'static str,
    is_error: Value,
    content: ToolResultContent,
}

fn any_printed_text() -> impl Strategy<Value = String> {
    "(\\PC|\n|\t){0,40}"
}

fn any_printed_content() -> impl Strategy<Value = ToolResultContent> {
    prop_oneof![
        any_printed_text().prop_map(ToolResultContent::Plain),
        vec(any_printed_text(), 0..3).prop_map(ToolResultContent::TextBlocks),
    ]
}

fn any_result_block() -> impl Strategy<Value = ResultBlock> {
    let block_type = prop_oneof![Just("tool_result"), Just("text")];
    (block_type, any_is_error(), any_printed_content()).prop_map(
        |(block_type, is_error, content)| ResultBlock {
            block_type,
            is_error,
            content,
        },
    )
}

fn render_result_block(block: &ResultBlock) -> Value {
    let mut rendered = json!({
        "type": block.block_type,
        "tool_use_id": CALL_ID,
        "content": render_tool_result_content(&block.content),
        "text": "a text block",
    });
    if !block.is_error.is_null() {
        rendered["is_error"] = block.is_error.clone();
    }
    rendered
}

fn read_printed_text(content: &ToolResultContent) -> String {
    match content {
        ToolResultContent::Plain(text) => text.clone(),
        ToolResultContent::TextBlocks(texts) => texts.join("\n"),
    }
}

fn failed_content_line(content: &Value) -> String {
    let block = json!({
        "type": "tool_result",
        "tool_use_id": CALL_ID,
        "content": content,
        "is_error": true,
    });
    user_line(&json!([block]))
}

fn failed_answer(text: &str, unreadable_pictures: usize) -> Vec<AgentEvent> {
    let notice = AgentEvent::ToolFailed(UNREADABLE_PICTURE.to_owned());
    let mut agent_events = vec![answered_tool(CALL_ID, text, true)];
    agent_events.extend(vec![notice; unreadable_pictures]);
    agent_events
}

fn any_unreadable_content() -> impl Strategy<Value = (Value, usize)> {
    let picture = json!({"type": "image", "source": {"data": "aGk="}});
    prop_oneof![
        Just((Value::Null, 0)),
        any::<i64>().prop_map(|number| (json!(number), 0)),
        any::<String>().prop_map(|text| (json!({"text": text}), 0)),
        (0..LARGEST_BLOCK_COUNT).prop_map(move |picture_count| {
            (json!(vec![picture.clone(); picture_count]), picture_count)
        }),
    ]
}

proptest! {
    #[test]
    fn test_describe_tool_results_property_one_answer_per_result_block(
        blocks in vec(any_result_block(), 0..LARGEST_BLOCK_COUNT),
    ) {
        let rendered: Vec<Value> =
            blocks.iter().map(render_result_block).collect();

        let agent_events = parse_claude(&user_line(&json!(rendered)));

        let mut expected = Vec::new();
        for block in &blocks {
            if block.block_type == "tool_result" {
                let text = read_printed_text(&block.content);
                let has_failed = block.is_error == json!(true);
                expected.push(answered_tool(CALL_ID, &text, has_failed));
            }
        }
        prop_assert_eq!(agent_events, expected);
    }

    #[test]
    fn test_describe_tool_results_property_typed_messages_give_nothing(
        text in any::<String>(),
    ) {
        let typed_message = user_line(&json!(text));

        prop_assert_eq!(parse_claude(&typed_message), Vec::new());
    }

    #[test]
    fn test_describe_tool_results_property_outcome_only_flips_the_failure(
        content in any_printed_content(),
    ) {
        let succeeded =
            parse_claude(&tool_result_line(&content, ToolOutcome::Succeeded));
        let failed =
            parse_claude(&tool_result_line(&content, ToolOutcome::Failed));

        let text = read_printed_text(&content);
        prop_assert_eq!(succeeded, vec![answered_tool(CALL_ID, &text, false)]);
        prop_assert_eq!(failed, vec![answered_tool(CALL_ID, &text, true)]);
    }

    #[test]
    fn test_describe_tool_result_property_needs_a_true_error_flag(
        block in any_result_block(),
    ) {
        let line = user_line(&json!([render_result_block(&block)]));

        let agent_events = parse_claude(&line);

        let has_failure = agent_events.iter().any(|agent_event| {
            matches!(
                agent_event,
                AgentEvent::ToolAnswered(ToolAnswer {
                    has_failed: true,
                    ..
                })
            )
        });
        let is_failed_block = block.block_type == "tool_result"
            && block.is_error == json!(true);
        prop_assert_eq!(has_failure, is_failed_block);
    }

    #[test]
    fn test_describe_tool_results_property_other_block_types_give_nothing(
        block_type in "[a-z_]{1,12}",
        content in any_printed_content(),
    ) {
        prop_assume!(block_type != "tool_result");
        let block = json!({
            "type": block_type,
            "content": render_tool_result_content(&content),
            "is_error": true,
        });

        prop_assert_eq!(parse_claude(&user_line(&json!([block]))), Vec::new());
    }

    #[test]
    fn test_describe_tool_result_property_answers_need_no_tool_id(
        content in any_printed_content(),
    ) {
        let block = json!({
            "type": "tool_result",
            "content": render_tool_result_content(&content),
            "is_error": true,
        });

        let agent_events = parse_claude(&user_line(&json!([block])));

        let text = read_printed_text(&content);
        prop_assert_eq!(agent_events, vec![answered_tool("", &text, true)]);
    }

    #[test]
    fn test_read_result_text_property_plain_text_keeps_its_padding(
        text in any_printed_text(),
        padding in "[ \n\t\r]{0,4}",
    ) {
        let padded = format!("{padding}{text}{padding}");

        let agent_events = parse_claude(&failed_content_line(&json!(padded)));

        let expected = answered_tool(CALL_ID, &padded, true);
        prop_assert_eq!(agent_events, vec![expected]);
    }

    #[test]
    fn test_read_result_text_property_unreadable_content_is_empty(
        (content, picture_count) in any_unreadable_content(),
    ) {
        let agent_events = parse_claude(&failed_content_line(&content));

        prop_assert_eq!(agent_events, failed_answer("", picture_count));
    }

    #[test]
    fn test_read_result_text_property_missing_content_is_empty(
        tool_use_id in "toolu_[a-zA-Z0-9]{1,12}",
    ) {
        let block = json!({
            "type": "tool_result",
            "tool_use_id": tool_use_id,
            "is_error": true,
        });

        let agent_events = parse_claude(&user_line(&json!([block])));

        let expected = answered_tool(&tool_use_id, "", true);
        prop_assert_eq!(agent_events, vec![expected]);
    }

    #[test]
    fn test_join_text_blocks_property_keeps_order_with_line_breaks(
        texts in vec("[a-zA-Z0-9é中 .:]{1,12}", 1..LARGEST_BLOCK_COUNT),
    ) {
        let content = ToolResultContent::TextBlocks(texts.clone());
        let line = tool_result_line(&content, ToolOutcome::Failed);

        let agent_events = parse_claude(&line);

        let joined = texts.join("\n");
        let expected = answered_tool(CALL_ID, &joined, true);
        prop_assert_eq!(agent_events, vec![expected]);
    }

    #[test]
    fn test_join_text_blocks_property_skips_blocks_without_text(
        texts in vec("[a-z]{1,8}", 1..LARGEST_BLOCK_COUNT),
        number in any::<i64>(),
    ) {
        let mut blocks = Vec::new();
        for text in &texts {
            blocks.push(json!({"type": "image", "source": {}}));
            blocks.push(json!({"type": "text", "text": text}));
            blocks.push(json!({"type": "text", "text": number}));
        }

        let agent_events = parse_claude(&failed_content_line(&json!(blocks)));

        let joined = texts.join("\n");
        prop_assert_eq!(agent_events, failed_answer(&joined, texts.len()));
    }

    #[test]
    fn test_join_text_blocks_property_one_block_reads_like_plain_text(
        text in any::<String>(),
    ) {
        let block_content = ToolResultContent::TextBlocks(vec![text.clone()]);
        let plain_content = ToolResultContent::Plain(text);

        let from_blocks = parse_claude(&tool_result_line(
            &block_content,
            ToolOutcome::Failed,
        ));
        let from_plain = parse_claude(&tool_result_line(
            &plain_content,
            ToolOutcome::Failed,
        ));

        prop_assert_eq!(from_blocks, from_plain);
    }
}
