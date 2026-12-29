use orchestration_api::work::RunEvent;
use orchestration_core::run::LogLine;
use orchestration_core::tool_activity::{FileChange, ToolCall, ToolOutput};
use orchestration_node::content_sealing::{
    open_log_line, seal_log_line, seal_run_event,
};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::sealing_properties::sealing_samples::{
    SEALING_CASES, hostile_text_strategy, is_hex_only_sealed_text,
    is_unreadable, tamper_sealed_text, workspace_number,
};
use crate::support::entity_strategies::{sample_keyring, sample_log_line};
use crate::support::test_device::fail;

const LARGEST_FILE_CHANGE_COUNT: usize = 3;

fn any_file_change() -> impl Strategy<Value = FileChange> {
    (
        hostile_text_strategy(),
        hostile_text_strategy(),
        hostile_text_strategy(),
    )
        .prop_map(|(path, old_text, new_text)| FileChange {
            path,
            old_text,
            new_text,
        })
}

fn any_tool_call() -> impl Strategy<Value = ToolCall> {
    (
        hostile_text_strategy(),
        hostile_text_strategy(),
        hostile_text_strategy(),
        vec(any_file_change(), 0..LARGEST_FILE_CHANGE_COUNT),
    )
        .prop_map(|(call_id, tool, input, file_changes)| ToolCall {
            call_id,
            tool,
            input,
            file_changes,
        })
}

fn any_tool_output() -> impl Strategy<Value = ToolOutput> {
    (hostile_text_strategy(), hostile_text_strategy()).prop_map(
        |(call_id, text)| ToolOutput {
            call_id,
            text,
            file_diffs: Vec::new(),
        },
    )
}

fn call_line(text: &str, call: ToolCall) -> LogLine {
    LogLine {
        tool_call: Some(call),
        ..sample_log_line(text)
    }
}

fn output_line(text: &str, output: ToolOutput) -> LogLine {
    LogLine {
        is_error: true,
        tool_output: Some(output),
        ..sample_log_line(text)
    }
}

fn collect_tool_call_texts(call: &ToolCall) -> Vec<String> {
    let mut texts = vec![call.call_id.clone(), call.tool.clone()];
    texts.push(call.input.clone());
    for change in &call.file_changes {
        texts.push(change.path.clone());
        texts.push(change.old_text.clone());
        texts.push(change.new_text.clone());
    }
    texts
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SEALING_CASES))]

    #[test]
    fn test_seal_log_line_property_hides_every_tool_call_text(
        text in hostile_text_strategy(),
        call in any_tool_call(),
    ) {
        let (workspace_key, _) =
            sample_keyring(workspace_number(11)).map_err(fail)?;
        let line = call_line(&text, call.clone());

        let sealed = seal_log_line(&workspace_key, &line).map_err(fail)?;

        let Some(sealed_call) = sealed.tool_call else {
            return Err(fail("the sealed line lost its tool call"));
        };
        let change_count = call.file_changes.len();
        prop_assert_eq!(sealed_call.file_changes.len(), change_count);
        for sealed_text in collect_tool_call_texts(&sealed_call) {
            prop_assert!(is_hex_only_sealed_text(&sealed_text));
        }
        prop_assert!(is_hex_only_sealed_text(&sealed.text));
        prop_assert_eq!(sealed.tool_output, None);
    }

    #[test]
    fn test_seal_log_line_property_hides_the_tool_output_text(
        text in hostile_text_strategy(),
        output in any_tool_output(),
    ) {
        let (workspace_key, _) =
            sample_keyring(workspace_number(11)).map_err(fail)?;
        let line = output_line(&text, output);

        let sealed = seal_log_line(&workspace_key, &line).map_err(fail)?;

        let Some(sealed_output) = sealed.tool_output else {
            return Err(fail("the sealed line lost its tool output"));
        };
        prop_assert!(is_hex_only_sealed_text(&sealed_output.call_id));
        prop_assert!(is_hex_only_sealed_text(&sealed_output.text));
        prop_assert!(sealed.is_error);
        prop_assert_eq!(sealed.tool_call, None);
    }

    #[test]
    fn test_open_log_line_property_round_trips_tool_details(
        text in hostile_text_strategy(),
        call in any_tool_call(),
        output in any_tool_output(),
    ) {
        let (workspace_key, keyring) =
            sample_keyring(workspace_number(12)).map_err(fail)?;
        let lines = [
            call_line(&text, call),
            output_line(&text, output),
            sample_log_line(&text),
        ];

        for line in &lines {
            let sealed = seal_log_line(&workspace_key, line).map_err(fail)?;
            let opened = open_log_line(&keyring, &sealed).map_err(fail)?;
            prop_assert_eq!(&opened, line);
        }
    }

    #[test]
    fn test_open_log_line_property_detects_a_tampered_tool_detail(
        call in any_tool_call(),
        output in any_tool_output(),
        position in any::<Index>(),
        shift in any::<u8>(),
    ) {
        let (workspace_key, keyring) =
            sample_keyring(workspace_number(12)).map_err(fail)?;
        let sealed_call_line =
            seal_log_line(&workspace_key, &call_line("Ran ls", call))
                .map_err(fail)?;
        let sealed_output_line =
            seal_log_line(&workspace_key, &output_line("ok", output))
                .map_err(fail)?;

        let mut tampered_call_line = sealed_call_line;
        if let Some(sealed_call) = tampered_call_line.tool_call.as_mut() {
            sealed_call.input =
                tamper_sealed_text(&sealed_call.input, position, shift);
        }
        let mut tampered_output_line = sealed_output_line;
        let tampered_output = tampered_output_line.tool_output.as_mut();
        if let Some(sealed_output) = tampered_output {
            sealed_output.text =
                tamper_sealed_text(&sealed_output.text, position, shift);
        }

        let call_outcome = open_log_line(&keyring, &tampered_call_line);
        let output_outcome = open_log_line(&keyring, &tampered_output_line);

        prop_assert!(is_unreadable(&call_outcome), "{:?}", call_outcome);
        prop_assert!(is_unreadable(&output_outcome), "{:?}", output_outcome);
    }

    #[test]
    fn test_open_log_line_property_refuses_plain_tool_details(
        call in any_tool_call(),
    ) {
        let (workspace_key, keyring) =
            sample_keyring(workspace_number(12)).map_err(fail)?;
        let line = call_line("x", call.clone());
        let mut sealed =
            seal_log_line(&workspace_key, &line).map_err(fail)?;
        sealed.tool_call = Some(call);

        let outcome = open_log_line(&keyring, &sealed);

        prop_assert!(is_unreadable(&outcome), "{:?}", outcome);
    }

    #[test]
    fn test_seal_run_event_property_log_events_seal_their_tool_details(
        text in hostile_text_strategy(),
        call in any_tool_call(),
    ) {
        let (workspace_key, keyring) =
            sample_keyring(workspace_number(13)).map_err(fail)?;
        let line = call_line(&text, call);
        let event = RunEvent::LogAppended { line: line.clone() };

        let sealed = seal_run_event(&workspace_key, &event).map_err(fail)?;

        let RunEvent::LogAppended { line: sealed_line } = sealed else {
            return Err(fail("the log event changed its kind"));
        };
        let Some(sealed_call) = sealed_line.tool_call.as_ref() else {
            return Err(fail("the sealed event lost its tool call"));
        };
        prop_assert!(is_hex_only_sealed_text(&sealed_call.input));
        let opened = open_log_line(&keyring, &sealed_line).map_err(fail)?;
        prop_assert_eq!(opened, line);
    }
}
