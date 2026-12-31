use std::collections::BTreeSet;

use agon_modules::agents::{ToolCall, ToolOutput};
use agon_modules::tasks::{
    LONGEST_LOG, LONGEST_LOG_LINE, LogLine, drop_oldest_lines, fit_log_line,
};
use agon_shared::content::measure_saved;
use chrono::DateTime;
use proptest::collection::vec;
use proptest::option;
use proptest::prelude::*;

const CASES: u32 = 24;
const MOST_LINES: usize = 40;
const STEP_COUNT: usize = 4;
const LONGEST_TEXT: usize = LONGEST_LOG / 8;
const LONGEST_DETAIL: usize = LONGEST_LOG_LINE * 3 / 2;

fn write_line(step_number: usize, length: usize) -> LogLine {
    LogLine {
        at: DateTime::UNIX_EPOCH,
        step_name: format!("step-{step_number}"),
        text: "a".repeat(length),
        is_error: false,
        tool_call: None,
        tool_output: None,
    }
}

fn call_tool(input_length: usize) -> ToolCall {
    ToolCall {
        call_id: "call".to_owned(),
        tool: "tool".to_owned(),
        input: "c".repeat(input_length),
        file_changes: Vec::new(),
    }
}

fn answer(text: String) -> ToolOutput {
    ToolOutput {
        call_id: "call".to_owned(),
        text,
        file_diffs: Vec::new(),
    }
}

fn any_line() -> impl Strategy<Value = LogLine> {
    (0..STEP_COUNT, 0..LONGEST_TEXT)
        .prop_map(|(step_number, length)| write_line(step_number, length))
}

fn numbered(lines: Vec<LogLine>) -> Vec<LogLine> {
    let mut numbered_lines = Vec::new();
    for (position, line) in lines.into_iter().enumerate() {
        let text = format!("{position} {}", line.text);
        numbered_lines.push(LogLine { text, ..line });
    }
    numbered_lines
}

fn read_number(line: &LogLine) -> usize {
    let number = line.text.split(' ').next().unwrap_or_default();
    number.parse().expect("each line starts with its number")
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    #[test]
    fn test_drop_oldest_lines_property_the_newest_lines_stay(
        lines in vec(any_line(), 0..MOST_LINES),
    ) {
        let whole_log = numbered(lines);
        let mut log = whole_log.clone();

        drop_oldest_lines(&mut log);

        let mut newest_of_steps = BTreeSet::new();
        let mut later_bytes = 0;
        let mut expected_numbers = Vec::new();
        for (position, line) in whole_log.iter().enumerate().rev() {
            let is_newest = newest_of_steps.insert(&line.step_name);
            later_bytes += measure_saved(line);
            if later_bytes <= LONGEST_LOG || is_newest {
                expected_numbers.push(position);
            }
        }
        expected_numbers.reverse();
        let kept_numbers: Vec<usize> = log.iter().map(read_number).collect();
        prop_assert_eq!(kept_numbers, expected_numbers);
        let largest_rest = STEP_COUNT * (LONGEST_TEXT + LONGEST_TEXT / 2);
        let kept_bytes: usize = log.iter().map(measure_saved).sum();
        prop_assert!(kept_bytes <= LONGEST_LOG + largest_rest);
    }

    #[test]
    fn test_fit_log_line_property_a_line_loses_only_what_is_too_long(
        text_length in 0..LONGEST_DETAIL,
        call_length in option::of(0..LONGEST_DETAIL),
        output_length in option::of(0..LONGEST_DETAIL),
    ) {
        let line = LogLine {
            tool_call: call_length.map(call_tool),
            tool_output: output_length
                .map(|length| answer("o".repeat(length))),
            ..write_line(0, text_length)
        };
        let bare_line = write_line(0, text_length);

        let fitted = fit_log_line(&line);

        if measure_saved(&line) <= LONGEST_LOG_LINE {
            prop_assert!(fitted.is_ok_and(|kept| kept == line));
        } else if measure_saved(&bare_line) <= LONGEST_LOG_LINE {
            prop_assert!(fitted.is_ok_and(|kept| kept == bare_line));
        } else {
            prop_assert!(fitted.is_err());
        }
    }

    #[test]
    fn test_measure_saved_property_counts_the_bytes_that_are_saved(
        text in any::<String>(),
        output in option::of(any::<String>()),
    ) {
        let line = LogLine {
            text,
            tool_output: output.map(answer),
            ..write_line(0, 0)
        };

        let saved = serde_json::to_vec(&line).expect("a line is written");

        prop_assert_eq!(measure_saved(&line), saved.len());
    }
}
