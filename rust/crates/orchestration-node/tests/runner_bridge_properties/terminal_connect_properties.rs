use orchestration_node::live_link_messages::{
    RunnerMessage, encode_link_message,
};
use orchestration_node::node_error::NodeError;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::test_runner::TestCaseError;
use serde_json::{Value, json};

use crate::local_network_properties::link_message_samples as link_samples;
use crate::runner_bridge_properties::terminal_answer_desk::{
    LinkEnding, TerminalDesk, TerminalScript, lock_shared_desk,
};
use crate::support::test_device::fail;

const ANSWER_CASES: u32 = 2;
const SILENT_CASES: u32 = 1;
const REASON_PATTERN: &str = "[a-z][a-z ]{0,30}";
const TEXT_PATTERN: &str = "[a-z]{1,40}";
const LONGEST_NOISE: usize = 40;
const UNREADABLE_START: &str = "the live link message could not be read";
const CLOSED_LINK_REASON: &str = "the runner closed the link";

type Frames = Vec<Vec<u8>>;

fn stay_open_after(frames: Frames) -> TerminalScript {
    TerminalScript {
        frames,
        ending: LinkEnding::StayOpen,
    }
}

fn close_after(frames: Frames) -> TerminalScript {
    TerminalScript {
        frames,
        ending: LinkEnding::Close,
    }
}

fn stop_reading_after(frames: Frames) -> TerminalScript {
    TerminalScript {
        frames,
        ending: LinkEnding::StopReading,
    }
}

fn break_off_after(frames: Frames) -> TerminalScript {
    TerminalScript {
        frames,
        ending: LinkEnding::BreakOff,
    }
}

fn encode(message: &RunnerMessage) -> Result<Vec<u8>, TestCaseError> {
    encode_link_message(message).map_err(fail)
}

fn refusal(reason: &str) -> RunnerMessage {
    RunnerMessage::Refused {
        reason: reason.to_owned(),
    }
}

fn unrelated_message() -> impl Strategy<Value = Vec<u8>> {
    link_samples::runner_message_strategy().prop_filter_map(
        "a message about something else",
        |message| {
            let is_expected = matches!(
                message,
                RunnerMessage::Accepted
                    | RunnerMessage::Refused { .. }
                    | RunnerMessage::TerminalText { .. }
            );
            if is_expected {
                return None;
            }
            encode_link_message(&message).ok()
        },
    )
}

fn noise() -> impl Strategy<Value = Vec<u8>> {
    vec(any::<u8>(), 0..LONGEST_NOISE)
}

fn show_and_end(
    text: &str,
    ending_frame: Option<Vec<u8>>,
) -> Result<Value, TestCaseError> {
    let shown = RunnerMessage::TerminalText {
        text: text.to_owned(),
    };
    let mut frames = vec![encode(&RunnerMessage::Accepted)?, encode(&shown)?];
    let script = match ending_frame {
        Some(ending_frame) => {
            frames.push(ending_frame);
            stay_open_after(frames)
        }
        None => close_after(frames),
    };

    let desk = lock_shared_desk().map_err(fail)?;
    let terminal_id = desk.open(script).map_err(fail)?;
    let view = desk.wait_for_end(&terminal_id).map_err(fail)?;
    let typed = desk.type_keys(&terminal_id, text);
    prop_assert_eq!(typed, Err(NodeError::NoOpenTerminal.to_string()));
    prop_assert_eq!(&view["lines"][0], &json!(text));
    Ok(view)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(ANSWER_CASES))]

    #[test]
    fn test_connect_terminal_property_a_refusal_tells_its_reason(
        reason in REASON_PATTERN,
    ) {
        let desk = lock_shared_desk().map_err(fail)?;

        let opened =
            desk.open(stay_open_after(vec![encode(&refusal(&reason))?]));

        let expected = NodeError::TerminalRefused(reason).to_string();
        prop_assert_eq!(opened, Err(expected));
    }

    #[test]
    fn test_connect_terminal_property_a_closed_link_opens_nothing(
        _seed in any::<u8>(),
    ) {
        let desk = lock_shared_desk().map_err(fail)?;

        let opened = desk.open(close_after(Vec::new()));

        let problem = opened.err().unwrap_or_default();
        prop_assert!(problem.contains(CLOSED_LINK_REASON), "{}", problem);
    }

    #[test]
    fn test_connect_terminal_property_an_unrelated_answer_opens_nothing(
        frame in prop_oneof![unrelated_message(), noise()],
    ) {
        let desk = lock_shared_desk().map_err(fail)?;

        let opened = desk.open(stay_open_after(vec![frame]));

        let problem = opened.err().unwrap_or_default();
        prop_assert!(problem.starts_with(UNREADABLE_START), "{}", problem);
    }

    #[test]
    fn test_relay_terminal_property_a_late_refusal_ends_with_its_reason(
        text in TEXT_PATTERN,
        reason in REASON_PATTERN,
    ) {
        let view = show_and_end(&text, Some(encode(&refusal(&reason))?))?;

        prop_assert_eq!(&view["problem"], &json!(reason));
    }

    #[test]
    fn test_relay_terminal_property_an_unrelated_message_is_a_problem(
        text in TEXT_PATTERN,
        message in unrelated_message(),
        noise in noise(),
    ) {
        for frame in [message, noise] {
            let view = show_and_end(&text, Some(frame))?;

            let problem = view["problem"].as_str().unwrap_or_default();
            prop_assert!(!problem.is_empty(), "{}", view);
        }
    }

    #[test]
    fn test_send_requests_property_a_runner_that_stops_reading_is_a_problem(
        keys in TEXT_PATTERN,
    ) {
        let accepted = encode(&RunnerMessage::Accepted)?;
        let script = stop_reading_after(vec![accepted]);
        let desk = lock_shared_desk().map_err(fail)?;
        let terminal_id = desk.open(script).map_err(fail)?;

        let view = desk.type_until_end(&terminal_id, &keys).map_err(fail)?;

        let problem = view["problem"].as_str().unwrap_or_default();
        prop_assert!(!problem.is_empty(), "{}", view);
    }

    #[test]
    fn test_receive_texts_property_a_link_that_breaks_is_a_problem(
        keys in TEXT_PATTERN,
    ) {
        let accepted = encode(&RunnerMessage::Accepted)?;
        let script = break_off_after(vec![accepted]);
        let desk = lock_shared_desk().map_err(fail)?;
        let terminal_id = desk.open(script).map_err(fail)?;

        desk.type_keys(&terminal_id, &keys).map_err(fail)?;
        let view = desk.wait_for_end(&terminal_id).map_err(fail)?;

        let problem = view["problem"].as_str().unwrap_or_default();
        prop_assert!(!problem.is_empty(), "{}", view);
    }

    #[test]
    fn test_relay_terminal_property_a_runner_that_leaves_is_no_problem(
        text in TEXT_PATTERN,
    ) {
        let view = show_and_end(&text, None)?;

        prop_assert_eq!(&view["problem"], &Value::Null);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SILENT_CASES))]

    #[test]
    fn test_connect_terminal_property_a_silent_runner_is_not_awaited_forever(
        _seed in any::<u8>(),
    ) {
        let desk = TerminalDesk::start().map_err(fail)?;

        let opened = desk.open(stay_open_after(Vec::new()));

        prop_assert_eq!(opened, Err(NodeError::LinkTimedOut.to_string()));
    }
}
