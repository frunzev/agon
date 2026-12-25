use std::env;
use std::fs;
use std::process::Command;
use std::time::Duration;

use orchestration_core::identifiers::TaskId;
use orchestration_core::peer_address::PeerAddress;
use orchestration_core::terminal_screen::TerminalSize;
use orchestration_node::identity_store::{FileIdentityStore, IdentityStore};
use orchestration_node::live_link_messages::{
    ClientMessage, RunnerMessage, TerminalPlace, TerminalRequest,
    decode_link_message, encode_link_message,
};
use orchestration_node::node_error::NodeError;
use orchestration_node::terminals::{
    LARGEST_TERMINAL_SIDE, LONGEST_TYPED_TEXT,
};
use orchestration_p2p::peer_endpoint::PeerEndpoint;
use proptest::prelude::*;
use proptest::test_runner::{TestCaseError, TestRunner};
use tempfile::TempDir;
use tokio::runtime::Runtime;
use tokio::time::timeout;
use uuid::Uuid;

use crate::local_network_properties::link_message_samples as link_samples;
use crate::runner_launch_properties::launch_desk::local_settings;
use crate::support::direct_endpoint::bind_direct_endpoint;
use crate::support::hosted_runner::WORKTREES_FOLDER_NAME;
use crate::support::live_link_exchange::exchange_message;
use crate::support::paired_nodes::{PairedNodes, read_announced_address};
use crate::support::runner_access::test_runtime;
use crate::support::test_device::{describe, fail};
use crate::support::test_rerun::{is_rerun, rerun_alone};
use crate::support::waiting::wait_for;

const TEST_NAME: &str = concat!(
    "runner_bridge_properties::terminal_request_properties::",
    "test_receive_requests_property_a_wrong_request_ends_the_terminal",
);
const REQUEST_CASES: u32 = 8;
const REQUEST_LIMIT: Duration = Duration::from_secs(30);
const IDENTITY_FILE_NAME: &str = "device-identity.key";
const SAFE_ENVIRONMENT: [(&str, &str); 2] =
    [("PATH", "/usr/bin:/bin"), ("SHELL", "/bin/sh")];
const HOME_VARIABLE: &str = "HOME";
const UNREADABLE_START: &str = "the live link message could not be read";
const USUAL_SIZE: TerminalSize = TerminalSize {
    columns: 80,
    rows: 24,
};

#[derive(Clone, Debug)]
struct WrongRequest {
    frame: Vec<u8>,
    refusal_start: Option<String>,
}

#[derive(Debug)]
struct ShellDesk {
    place: TerminalPlace,
    runner_address: PeerAddress,
    client_endpoint: PeerEndpoint,
    runtime: Runtime,
    _nodes: PairedNodes,
}

fn encode_request(request: TerminalRequest) -> Vec<u8> {
    let message = ClientMessage::Terminal { request };
    encode_link_message(&message).unwrap_or_default()
}

fn wrong_request_strategy() -> impl Strategy<Value = WrongRequest> {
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
    prop_oneof![unrelated, noise, badly_sized, too_long]
}

impl ShellDesk {
    fn start() -> Result<Self, String> {
        let nodes =
            PairedNodes::start(local_settings(&["mac".to_owned()], 1))?;
        let runner_address =
            wait_for(REQUEST_LIMIT, "the runner's address", || {
                read_announced_address(&nodes.runner)
            })?;
        wait_for(REQUEST_LIMIT, "the client's address", || {
            read_announced_address(&nodes.client)
        })?;

        let task_id = Uuid::new_v4();
        let folder_name = format!("task-{}-run-1", task_id.simple());
        let worktrees = nodes.runner_data.path().join(WORKTREES_FOLDER_NAME);
        fs::create_dir_all(worktrees.join(folder_name)).map_err(describe)?;

        let identity_path = nodes.client_data.path().join(IDENTITY_FILE_NAME);
        let client_store = FileIdentityStore::new(identity_path);
        let client_secret = client_store.load_peer_secret();
        let client_secret = client_secret
            .map_err(describe)?
            .ok_or("the client has no peer secret")?;
        let runtime = test_runtime()?;
        let client_endpoint =
            runtime.block_on(bind_direct_endpoint(*client_secret))?;
        Ok(Self {
            place: TerminalPlace::TaskFolder {
                task_id: TaskId(task_id),
                run_number: 1,
            },
            runner_address,
            client_endpoint,
            runtime,
            _nodes: nodes,
        })
    }

    fn send_wrong_request(
        &self,
        frame: &[u8],
    ) -> Result<Option<String>, String> {
        let ending = self.read_ending_after(frame);
        self.runtime.block_on(async {
            timeout(REQUEST_LIMIT, ending).await.map_err(describe)?
        })
    }

    async fn read_ending_after(
        &self,
        frame: &[u8],
    ) -> Result<Option<String>, String> {
        let connecting = self.client_endpoint.connect(&self.runner_address);
        let mut link = connecting.await.map_err(describe)?;
        let opening = ClientMessage::OpenTerminal {
            place: self.place,
            size: USUAL_SIZE,
        };
        let answer = exchange_message(&mut link, &opening).await?;
        if answer != RunnerMessage::Accepted {
            return Err(format!("the terminal did not open: {answer:?}"));
        }

        link.sender.send_frame(frame).await.map_err(describe)?;
        while let Ok(Some(received)) = link.receiver.receive_frame().await {
            let message = decode_link_message(&received).map_err(describe)?;
            if let RunnerMessage::Refused { reason } = message {
                return Ok(Some(reason));
            }
        }
        Ok(None)
    }
}

fn rerun_with_an_empty_home() -> Result<String, String> {
    let home = TempDir::new().map_err(describe)?;
    let mut test_program = Command::new(env::current_exe().map_err(describe)?);
    test_program
        .envs(SAFE_ENVIRONMENT)
        .env(HOME_VARIABLE, home.path());
    rerun_alone(test_program, TEST_NAME)
}

fn check_ending(
    desk: &ShellDesk,
    wrong_request: &WrongRequest,
) -> Result<(), TestCaseError> {
    let refusal = desk
        .send_wrong_request(&wrong_request.frame)
        .map_err(fail)?;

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
    let checked = TestRunner::new(configuration)
        .run(&wrong_request_strategy(), |wrong_request| {
            check_ending(&desk, &wrong_request)
        });

    assert!(checked.is_ok(), "{checked:?}");
}
