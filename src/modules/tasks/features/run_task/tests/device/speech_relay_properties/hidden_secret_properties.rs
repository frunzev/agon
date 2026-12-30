use agon_modules::agents::AgentKind;
use agon_modules::tasks::RunEvent;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::Index;
use serde_json::json;

use crate::run_task::device::speech_relay_properties::speech_relay_support::{
    any_agent, gemini_finished_line, gemini_speech_lines,
    relay_until_output_ends,
};
use crate::support::runner::event_queries::{chat_texts, log_texts};
use crate::support::runner::support::to_case_error;

const RELAY_CASES: u32 = 12;
const SECRET_PATTERN: &str = "ghp_[A-Za-z0-9]{36}";
const HIDDEN_SECRET: &str = "ghp_••••••••";
const COLOUR_CODES: &str = "\u{1b}\\[[0-9]{0,2}m";

fn cut_text(text: &str, cuts: &[Index]) -> Vec<String> {
    let mut places: Vec<usize> =
        cuts.iter().map(|cut| cut.index(text.len())).collect();
    places.sort_unstable();
    places.push(text.len());
    let mut parts = Vec::new();
    let mut start = 0;
    for place in places {
        parts.push(text[start..place].to_owned());
        start = place;
    }
    parts
}

fn relay_lines(
    agent: AgentKind,
    lines: &[String],
) -> Result<Vec<RunEvent>, TestCaseError> {
    let (_ending, events) =
        relay_until_output_ends(agent, lines).map_err(to_case_error)?;
    Ok(events)
}

fn check_secret_is_hidden(
    events: &[RunEvent],
    secret: &str,
) -> Result<(), TestCaseError> {
    let ending = secret.trim_start_matches("ghp_");
    let mut shown_texts = log_texts(events);
    shown_texts.extend(chat_texts(events));
    prop_assert!(!shown_texts.is_empty());
    for shown in &shown_texts {
        prop_assert!(!shown.contains(ending), "{}", shown);
        prop_assert!(shown.contains(HIDDEN_SECRET), "{}", shown);
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(RELAY_CASES))]

    #[test]
    fn test_relay_line_property_a_secret_cut_into_messages_is_hidden(
        before in "[a-z]{1,8}",
        secret in SECRET_PATTERN,
        cuts in vec(any::<Index>(), 1..4),
        colour in proptest::option::of(COLOUR_CODES),
        has_finished in any::<bool>(),
    ) {
        let said = format!("{before} {secret} done");
        let separator = colour.unwrap_or_default();
        let mut parts = cut_text(&said, &cuts);
        for part in &mut parts {
            part.push_str(&separator);
        }
        let mut lines = gemini_speech_lines(&parts);
        if has_finished {
            lines.push(gemini_finished_line());
        }

        let mut events = relay_lines(AgentKind::GeminiCli, &lines)?;

        events.retain(|event| match event {
            RunEvent::LogAppended { line } => line.text != "Finished",
            _ => true,
        });
        check_secret_is_hidden(&events, &secret)?;
    }

    #[test]
    fn test_relay_line_property_a_coloured_secret_in_a_plain_line_is_hidden(
        agent in any_agent(),
        before in "[a-z]{1,8}",
        secret in SECRET_PATTERN,
        cuts in vec(any::<Index>(), 1..4),
        colour in COLOUR_CODES,
    ) {
        let coloured = cut_text(&secret, &cuts).join(&colour);

        let events = relay_lines(agent, &[format!("{before} {coloured} .")])?;

        check_secret_is_hidden(&events, &secret)?;
    }

    #[test]
    fn test_relay_line_property_a_coloured_secret_in_a_message_is_hidden(
        secret in SECRET_PATTERN,
        cuts in vec(any::<Index>(), 1..4),
        colour in COLOUR_CODES,
        is_tool_result in any::<bool>(),
    ) {
        let coloured = cut_text(&secret, &cuts).join(&colour);
        let line = if is_tool_result {
            json!({
                "type": "tool_result",
                "tool_id": "call-1",
                "status": "success",
                "output": format!("read {coloured}"),
            })
        } else {
            json!({
                "type": "error",
                "message": format!("refused {coloured}"),
            })
        };

        let events = relay_lines(AgentKind::GeminiCli, &[line.to_string()])?;

        let whole_events = format!("{events:?}");
        let ending = secret.trim_start_matches("ghp_");
        prop_assert!(!whole_events.contains(ending), "{}", whole_events);
        prop_assert!(whole_events.contains(HIDDEN_SECRET));
    }
}
