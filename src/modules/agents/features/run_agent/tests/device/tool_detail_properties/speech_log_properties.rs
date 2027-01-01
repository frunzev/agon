use agon_modules::agents::{
    AgentEvent, AgentLogLine, describe_agent_event_log_lines,
};
use agon_modules::tasks::LogLine;
use chrono::DateTime;
use proptest::collection::vec;
use proptest::prelude::*;

use crate::run_agent::device::tool_detail_properties::tool_detail_support::{
    any_long_text, is_capped_copy,
};

const SAID_PREFIX: &str = "Said: ";
const MAXIMUM_SAID_CHARACTERS: usize = 16_000;
const SAMPLE_TIME_SECONDS: i64 = 1_790_000_000;

fn any_spoken_line() -> impl Strategy<Value = String> {
    "[a-zA-Z0-9é中😀ñ̃.,:!?()*#`-][a-zA-Z0-9é中😀ñ̃ .,:!?()*#`-]{0,30}"
}

fn any_multi_line_speech() -> impl Strategy<Value = String> {
    let line_break = prop_oneof![Just("\n"), Just("\n\n"), Just("\n- ")];
    (vec((any_spoken_line(), line_break), 1..6)).prop_map(|pieces| {
        let mut speech = String::new();
        for (spoken_line, line_break) in pieces {
            speech.push_str(&spoken_line);
            speech.push_str(line_break);
        }
        speech.trim().to_owned()
    })
}

fn describe_said(speech: &str) -> Result<AgentLogLine, TestCaseError> {
    let said = AgentEvent::Said(speech.to_owned());
    let log_lines = describe_agent_event_log_lines(&[said]);
    match log_lines.as_slice() {
        [log_line] => Ok(log_line.clone()),
        _ => Err(TestCaseError::fail(format!("{log_lines:?}"))),
    }
}

fn read_said_text(log_line: &AgentLogLine) -> Result<&str, TestCaseError> {
    let said = log_line.text.strip_prefix(SAID_PREFIX);
    said.ok_or_else(|| TestCaseError::fail(log_line.text.clone()))
}

proptest! {
    #[test]
    fn test_keep_readable_speech_property_speech_is_kept_in_full(
        speech in any_multi_line_speech(),
        padding in "[ \n\t]{0,3}",
    ) {
        let padded = format!("{padding}{speech}{padding}");

        let log_line = describe_said(&padded)?;

        prop_assert_eq!(read_said_text(&log_line)?, speech.as_str());
        prop_assert!(!log_line.is_error);
        prop_assert_eq!(log_line.tool_call, None);
        prop_assert_eq!(log_line.tool_output, None);
    }

    #[test]
    fn test_keep_readable_speech_property_long_speech_stays_within_cap(
        speech in any_long_text(),
        first_word in "[a-z]{1,8}",
    ) {
        let spoken = format!("{first_word} {speech}");
        let trimmed = spoken.trim();

        let log_line = describe_said(&spoken)?;

        let said = read_said_text(&log_line)?;
        prop_assert!(said.chars().count() <= MAXIMUM_SAID_CHARACTERS);
        prop_assert!(is_capped_copy(said, trimmed, MAXIMUM_SAID_CHARACTERS));
    }

    #[test]
    fn test_keep_readable_speech_property_unicode_is_never_split(
        repeated_word in "[é中😀ñ̃]{1,4}",
        repeat_count in 3_990usize..4_010,
    ) {
        let speech = repeated_word.repeat(repeat_count);

        let log_line = describe_said(&speech)?;

        let said = read_said_text(&log_line)?;
        let kept = said.strip_suffix('…').unwrap_or(said);
        prop_assert!(speech.starts_with(kept));
        prop_assert!(said.chars().count() <= MAXIMUM_SAID_CHARACTERS);
    }

    #[test]
    fn test_keep_readable_speech_property_round_trips_through_log_lines(
        speech in any_multi_line_speech(),
    ) {
        let log_line = describe_said(&speech)?;
        let at = DateTime::from_timestamp(SAMPLE_TIME_SECONDS, 0)
            .ok_or_else(|| TestCaseError::fail("no sample time"))?;
        let stored_line = LogLine {
            at,
            step_name: "build".to_owned(),
            text: log_line.text.clone(),
            is_error: log_line.is_error,
            tool_call: log_line.tool_call,
            tool_output: log_line.tool_output,
        };

        let wire_text = serde_json::to_string(&stored_line)
            .map_err(|error| TestCaseError::fail(error.to_string()))?;
        let read_line: LogLine = serde_json::from_str(&wire_text)
            .map_err(|error| TestCaseError::fail(error.to_string()))?;

        let expected_text = format!("{SAID_PREFIX}{speech}");
        prop_assert_eq!(&read_line.text, &expected_text);
        prop_assert_eq!(read_line, stored_line);
    }

    #[test]
    fn test_keep_readable_speech_property_terminal_codes_never_show(
        speech in any_multi_line_speech(),
        colour in "[0-9]{1,2}",
    ) {
        let coloured = format!("\u{1b}[{colour}m{speech}\u{1b}[0m");

        let log_line = describe_said(&coloured)?;

        prop_assert_eq!(read_said_text(&log_line)?, speech.as_str());
    }

    #[test]
    fn test_keep_readable_speech_property_blank_speech_stays_out(
        blank in "[ \n\t]{0,4}",
    ) {
        let said = AgentEvent::Said(blank);

        let log_lines = describe_agent_event_log_lines(&[said]);

        prop_assert_eq!(log_lines, Vec::new());
    }

    #[test]
    fn test_keep_readable_speech_property_json_speech_is_kept_as_written(
        key in "[a-z]{1,8}",
        value in "[a-z ]{0,12}",
    ) {
        let pretty_drafted = format!("{{\n  \"{key}\": \"{value}\"\n}}");
        let drafted = serde_json::json!({key: value}).to_string();

        for speech in [drafted, pretty_drafted] {
            let log_line = describe_said(&speech)?;
            prop_assert_eq!(read_said_text(&log_line)?, speech.as_str());
        }
    }
}
