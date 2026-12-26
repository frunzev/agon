use orchestration_core::identifiers::{ProjectId, RunId};
use orchestration_node::live_link_messages::{
    ClientMessage, FileRequest, RepositoryReference, RunnerMessage,
};
use orchestration_p2p::peer_endpoint::PeerEndpoint;
use proptest::prelude::*;
use uuid::Uuid;

use crate::runner_bridge_properties::file_host_steps::{
    own_repository, repository_of,
};
use crate::runner_host_properties::live_chat_messages::{chat, unique_text};
use crate::runner_host_properties::live_link_steps::{
    LinkSide, ask, close_link, link_side, send_client_message, wait_for_chat,
    watch,
};
use crate::support::test_device::fail;

const TRUST_CASES: u32 = 2;
const UNTRUSTED_WATCHER: &str =
    "the peer is not a trusted client of this run's workspace";
const UNTRUSTED_READER: &str =
    "the peer is not a trusted client of this project's workspace";
const OTHER_ADDRESS_PATTERN: &str = "github\\.com/[a-z]{1,8}/[a-z]{1,8}";
const BRANCH: &str = "main";
const CLAIMED_RUN_COUNT: usize = 2;

fn claimed_run_ids(side: &LinkSide) -> [RunId; CLAIMED_RUN_COUNT] {
    [side.lone_run, side.shared_run]
}

fn refusal(reason: &str) -> RunnerMessage {
    RunnerMessage::Refused {
        reason: reason.to_owned(),
    }
}

fn request_of_kind(
    kind: usize,
    repository: RepositoryReference,
) -> FileRequest {
    match kind {
        0 => FileRequest::ListBranches { repository },
        1 => FileRequest::ListFolder {
            repository,
            branch: BRANCH.to_owned(),
            folder: String::new(),
        },
        _ => FileRequest::ReadFile {
            repository,
            branch: BRANCH.to_owned(),
            path: "src/app.ts".to_owned(),
        },
    }
}

fn ask_now(
    side: &LinkSide,
    endpoint: &PeerEndpoint,
    message: &ClientMessage,
) -> Result<RunnerMessage, String> {
    side.runtime.block_on(ask(endpoint, side.host, message))
}

async fn hear_after_another_leaves(
    side: &LinkSide,
    text: &str,
) -> Result<(), String> {
    let leaving = watch(side, side.shared_run).await?;
    let mut staying = watch(side, side.shared_run).await?;
    close_link(leaving).await?;
    send_client_message(&mut staying, &chat(text)).await?;
    wait_for_chat(&mut staying, text).await?;
    close_link(staying).await
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(TRUST_CASES))]

    #[test]
    fn test_authorize_watcher_property_a_stranger_hears_the_trust_problem(
        claimed_run_index in 0..CLAIMED_RUN_COUNT,
    ) {
        let side = link_side().map_err(fail)?;
        let run_id = claimed_run_ids(side)[claimed_run_index];

        let reply = ask_now(
            side,
            &side.stranger,
            &ClientMessage::Watch { run_id },
        )
        .map_err(fail)?;

        prop_assert_eq!(reply, refusal(UNTRUSTED_WATCHER));
    }

    #[test]
    fn test_authorize_watcher_property_a_stranger_is_never_accepted(
        number in any::<u128>(),
    ) {
        let side = link_side().map_err(fail)?;
        let run_id = RunId(Uuid::from_u128(number));

        let reply = ask_now(
            side,
            &side.stranger,
            &ClientMessage::Watch { run_id },
        )
        .map_err(fail)?;

        let is_refused = matches!(reply, RunnerMessage::Refused { .. });
        prop_assert!(is_refused, "{:?}", reply);
    }

    #[test]
    fn test_authorize_watcher_property_the_client_watches_every_claim(
        claimed_run_index in 0..CLAIMED_RUN_COUNT,
    ) {
        let side = link_side().map_err(fail)?;
        let run_id = claimed_run_ids(side)[claimed_run_index];

        let reply = ask_now(
            side,
            &side.client,
            &ClientMessage::Watch { run_id },
        )
        .map_err(fail)?;

        prop_assert_eq!(reply, RunnerMessage::Accepted);
    }

    #[test]
    fn test_authorize_file_reader_property_a_stranger_reader_is_refused(
        kind in 0_usize..3,
    ) {
        let side = link_side().map_err(fail)?;
        let repository = own_repository(side.host).map_err(fail)?;
        let request = request_of_kind(kind, repository);

        let reply = ask_now(
            side,
            &side.stranger,
            &ClientMessage::Browse { request },
        )
        .map_err(fail)?;

        prop_assert_eq!(reply, refusal(UNTRUSTED_READER));
    }

    #[test]
    fn test_authorize_file_reader_property_another_repository_is_refused(
        kind in 0_usize..3,
        address in OTHER_ADDRESS_PATTERN,
    ) {
        let side = link_side().map_err(fail)?;
        let repository = repository_of(side.host, &address).map_err(fail)?;
        let request = request_of_kind(kind, repository);

        let reply = ask_now(
            side,
            &side.client,
            &ClientMessage::Browse { request },
        )
        .map_err(fail)?;

        let expected =
            format!("the repository {address} is not part of the project");
        prop_assert_eq!(reply, refusal(&expected));
    }

    #[test]
    fn test_authorize_file_reader_property_an_unknown_project_is_refused(
        kind in 0_usize..3,
        number in any::<u128>(),
    ) {
        let side = link_side().map_err(fail)?;
        let own = own_repository(side.host).map_err(fail)?;
        let project_id = ProjectId(Uuid::from_u128(number));
        prop_assume!(project_id != own.project_id);
        let repository = RepositoryReference {
            project_id,
            address: own.address,
        };
        let request = request_of_kind(kind, repository);

        let reply = ask_now(
            side,
            &side.client,
            &ClientMessage::Browse { request },
        )
        .map_err(fail)?;

        prop_assert_eq!(reply, refusal(UNTRUSTED_READER));
    }

    #[test]
    fn test_subscribe_to_live_updates_property_a_leaver_keeps_others_fed(
        generated in "\\PC{0,30}",
    ) {
        let side = link_side().map_err(fail)?;
        let text = unique_text(&generated);

        let heard = side
            .runtime
            .block_on(hear_after_another_leaves(side, &text));

        prop_assert_eq!(heard, Ok(()));
    }
}
