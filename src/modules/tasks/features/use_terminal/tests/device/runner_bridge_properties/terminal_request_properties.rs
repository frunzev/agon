use agon_modules::devices::NodeError;
use agon_modules::tasks::{
    ClientMessage, LARGEST_TERMINAL_SIDE, LONGEST_TYPED_TEXT, RunnerMessage,
    TerminalRequest, decode_link_message, encode_link_message,
};
use agon_shared::content::TerminalSize;
use proptest::prelude::*;
use proptest::test_runner::{TestCaseError, TestRunner};
use tempfile::TempDir;

use crate::support::error_description::describe;
use crate::support::local_network_properties::link_message_samples as link_samples;
use crate::support::property_failure::fail;
use crate::support::runner_bridge_properties::shell_desk::{
    ShellDesk, USUAL_SIZE, rerun_with_home,
};
use crate::support::test_rerun::is_rerun;

const TEST_NAME: &str = concat!(
    "use_terminal::device::runner_bridge_properties::",
    "terminal_request_properties::",
    "test_receive_requests_property_a_wrong_request_ends_the_terminal",
);
const REQUEST_CASES: u32 = 2;
const UNREADABLE_START: &str = "the live link message could not be read";

#[derive(Clone, Debug)]
struct WrongRequest {
    frame: Vec<u8>,
    refusal_start: Option<String>,
}

fn encode_request(request: TerminalRequest) -> Vec<u8> {
    let message = ClientMessage::Terminal { request };
    encode_link_message(&message).unwrap_or_default()
}

fn wrong_requests_strategy() -> impl Strategy<Value = [WrongRequest; 4]> {
    let unrelated = link_samples::client_message_strategy().prop_filter_map(
        "a message that is no terminal request",
        |message| {
            if matches!(message, ClientMessage::Terminal { .. }) {
                return None;
            }
            let frame = encode_link_message(&message).ok()?;
            Some(WrongRequest {
                frame,
                refusal_start: None,
            })
        },
    );
    let noise = "[a-z]{1,20}".prop_map(|text| WrongRequest {
        frame: text.into_bytes(),
        refusal_start: Some(UNREADABLE_START.to_owned()),
    });
    let wrong_side =
        prop_oneof![Just(0), LARGEST_TERMINAL_SIDE + 1..=u16::MAX];
    let badly_sized = wrong_side.prop_map(|columns| {
        let size = TerminalSize {
            columns,
            ..USUAL_SIZE
        };
        WrongRequest {
            frame: encode_request(TerminalRequest::Resize { size }),
            refusal_start: Some(NodeError::InvalidTerminalSize.to_string()),
        }
    });
    let too_long = (1..LONGEST_TYPED_TEXT).prop_map(|extra_length| {
        let keys = "x".repeat(LONGEST_TYPED_TEXT + extra_length);
        WrongRequest {
            frame: encode_request(TerminalRequest::TypeKeys { keys }),
            refusal_start: Some(NodeError::TypedTextTooLong.to_string()),
        }
    });
    [
        unrelated.boxed(),
        noise.boxed(),
        badly_sized.boxed(),
        too_long.boxed(),
    ]
}

async fn read_ending_after(
    desk: &ShellDesk,
    frame: &[u8],
) -> Result<Option<String>, String> {
    let mut link = desk.open_shell().await?;
    link.sender.send_frame(frame).await.map_err(describe)?;
    while let Ok(Some(received)) = link.receiver.receive_frame().await {
        let message = decode_link_message(&received).map_err(describe)?;
        if let RunnerMessage::Refused { reason } = message {
            return Ok(Some(reason));
        }
    }
    Ok(None)
}

fn rerun_with_an_empty_home() -> Result<String, String> {
    let home = TempDir::new().map_err(describe)?;
    rerun_with_home(home.path(), TEST_NAME)
}

fn check_ending(
    desk: &ShellDesk,
    wrong_request: &WrongRequest,
) -> Result<(), TestCaseError> {
    let ending = read_ending_after(desk, &wrong_request.frame);
    let refusal = desk.block_in_time(ending).map_err(fail)?;

    match (&wrong_request.refusal_start, refusal) {
        (None, refusal) => prop_assert_eq!(refusal, None),
        (Some(expected_start), refusal) => {
            let reason = refusal.unwrap_or_default();
            prop_assert!(reason.starts_with(expected_start), "{}", reason);
        }
    }
    Ok(())
}

#[test]
fn test_receive_requests_property_a_wrong_request_ends_the_terminal() {
    if !is_rerun() {
        let rerun = rerun_with_an_empty_home();
        assert!(rerun.is_ok(), "{rerun:?}");
        return;
    }

    let desk = ShellDesk::start();
    let Ok(desk) = desk else {
        panic!("the runner opens shells: {desk:?}");
    };
    let configuration = ProptestConfig::with_cases(REQUEST_CASES);
    let checked = TestRunner::new(configuration).run(
        &wrong_requests_strategy(),
        |wrong_requests| {
            for wrong_request in &wrong_requests {
                check_ending(&desk, wrong_request)?;
            }
            Ok(())
        },
    );

    assert!(checked.is_ok(), "{checked:?}");
}
