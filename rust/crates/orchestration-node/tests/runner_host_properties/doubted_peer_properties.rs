use std::sync::LazyLock;
use std::time::Duration;

use orchestration_core::identifiers::{ProjectId, RunId};
use orchestration_core::terminal_screen::TerminalSize;
use orchestration_node::live_link_messages::{
    ClientMessage, FileRequest, RepositoryReference, RunnerMessage,
    TerminalPlace,
};
use orchestration_node::node_error::NodeError;
use proptest::prelude::*;
use serde_json::json;
use uuid::Uuid;

use crate::runner_host_properties::chat_watch_desk::open_chat_watch_desk;
use crate::runner_host_properties::doubt_desk::{
    DoubtDesk, LONGEST_TRUST, open_doubt_desk,
};
use crate::runner_host_properties::doubtful_server::DeviceListTrouble;
use crate::support::test_device::fail;
use crate::support::thread_serving::ADDRESS_SCHEME;

const DOUBT_CASES: u32 = 1;
const INNER_TEXT_PATTERN: &str = "inner-[a-z]{12,20}";
const ADDRESS_PATTERN: &str = "github\\.com/[a-z]{1,8}/[a-z]{1,8}";
const LATE_TIMER: Duration = Duration::from_secs(1);
const WORKSPACE_NAME: &str = "studio";
const FIRST_MESSAGE: &str = "Fix the login";

static DOUBT_DESK: LazyLock<Result<DoubtDesk, String>> =
    LazyLock::new(open_doubt_desk);

fn doubt_desk() -> Result<&'static DoubtDesk, TestCaseError> {
    DOUBT_DESK.as_ref().map_err(fail)
}

fn list_first_requests(
    run_id: RunId,
    project_number: u128,
    address: &str,
) -> [ClientMessage; 3] {
    let repository = RepositoryReference {
        project_id: ProjectId(Uuid::from_u128(project_number)),
        address: address.to_owned(),
    };
    [
        ClientMessage::Watch { run_id },
        ClientMessage::Browse {
            request: FileRequest::ListBranches { repository },
        },
        ClientMessage::OpenTerminal {
            place: TerminalPlace::HomeFolder,
            size: TerminalSize {
                columns: 80,
                rows: 24,
            },
        },
    ]
}

fn read_refusal(answer: RunnerMessage) -> Result<String, TestCaseError> {
    match answer {
        RunnerMessage::Refused { reason } => Ok(reason),
        other => Err(fail(format!("not refused: {other:?}"))),
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(DOUBT_CASES))]

    #[test]
    fn test_wait_for_lost_trust_property_an_unconfirmed_watch_ends_in_time(
        inner_text in INNER_TEXT_PATTERN,
    ) {
        let desk = doubt_desk()?;
        let troubles = [
            DeviceListTrouble::NoAnswer,
            DeviceListTrouble::Refusal(inner_text),
            DeviceListTrouble::UnreadableAnswer,
        ];

        for trouble in troubles {
            let watched =
                desk.watch_into_trouble(trouble).map_err(fail)?;

            read_refusal(watched.last_word)?;
            let heard_until = watched.heard_until;
            let is_in_time = heard_until <= LONGEST_TRUST + LATE_TIMER;
            prop_assert!(is_in_time, "{:?}", heard_until);
        }
    }

    #[test]
    fn test_wait_for_lost_trust_property_a_short_outage_keeps_a_watch(
        first_message in "[a-z]{1,8}",
    ) {
        let desk = open_chat_watch_desk(WORKSPACE_NAME, &first_message)
            .map_err(fail)?;
        let watching = ClientMessage::Watch {
            run_id: desk.task_run_id,
        };
        let server = &desk.computer.server;
        let workspace_id = json!(desk.computer.workspace_id);

        let last_word = desk.hear_last_word_after(&watching, || {
            server.stop()?;
            server.start_again()?;
            desk.remove_tablet_from(&workspace_id)
        });

        let reason = read_refusal(last_word.map_err(fail)?)?;
        prop_assert_eq!(reason, NodeError::UntrustedPeer.to_string());
    }

    #[test]
    fn test_refuse_unchecked_property_a_failed_check_tells_no_inner_text(
        inner_text in INNER_TEXT_PATTERN,
        project_number in any::<u128>(),
        address in ADDRESS_PATTERN,
    ) {
        let desk = doubt_desk()?;
        let requests =
            list_first_requests(desk.run_id, project_number, &address);

        for request in &requests {
            let trouble = DeviceListTrouble::Refusal(inner_text.clone());
            let answer =
                desk.ask_in_trouble(trouble, request).map_err(fail)?;

            let reason = read_refusal(answer)?;
            prop_assert!(!reason.contains(&inner_text), "{}", reason);
        }
    }

    #[test]
    fn test_refuse_unchecked_property_an_outage_names_no_address(
        project_number in any::<u128>(),
        address in ADDRESS_PATTERN,
    ) {
        let desk = open_chat_watch_desk(WORKSPACE_NAME, FIRST_MESSAGE)
            .map_err(fail)?;
        let server = &desk.computer.server;
        let server_place = server.address.trim_start_matches(ADDRESS_SCHEME);
        let requests =
            list_first_requests(desk.task_run_id, project_number, &address);
        server.stop().map_err(fail)?;

        for request in &requests {
            let answer = desk.ask_for_answer(request).map_err(fail)?;

            let reason = read_refusal(answer)?;
            prop_assert!(!reason.contains(server_place), "{}", reason);
        }
    }
}
