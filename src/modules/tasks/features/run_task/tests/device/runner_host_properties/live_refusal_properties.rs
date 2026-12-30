use std::time::Duration;

use agon_modules::devices::LinkPoint;
use agon_modules::tasks::{
    ClientMessage, FileRequest, RunnerMessage, TerminalRequest,
};
use agon_shared::ids::RunId;
use proptest::prelude::*;
use uuid::Uuid;

use crate::run_task::device::runner_host_properties::live_desk::{
    LiveDesk, live_desk, unique_text,
};
use crate::run_task::device::runner_host_properties::live_link_steps::{
    LinkSide, close_link, count_frames_until_end, has_chat, link_side,
    open_link, receive_message, send_client_message, wait_for_chat, watch,
};
use crate::support::property_failure::fail;
use crate::support::runner_bridge_properties::file_host_steps::own_repository;

const REFUSAL_CASES: u32 = 1;

#[derive(Clone, Debug)]
enum OneShotRequest {
    OtherRunnerWatch,
    OtherRunnerBrowse,
    KeysFirst(String),
    UnclaimedWatch(u128),
    ClientBrowse,
}

fn refusing_request_strategy() -> impl Strategy<Value = OneShotRequest> {
    prop_oneof![
        Just(OneShotRequest::OtherRunnerWatch),
        Just(OneShotRequest::OtherRunnerBrowse),
        "\\PC{0,20}".prop_map(OneShotRequest::KeysFirst),
        any::<u128>().prop_map(OneShotRequest::UnclaimedWatch),
    ]
}

fn one_shot_request_strategy() -> impl Strategy<Value = OneShotRequest> {
    prop_oneof![
        refusing_request_strategy(),
        Just(OneShotRequest::ClientBrowse),
    ]
}

fn choose_caller<'side>(
    side: &'side LinkSide,
    request: &OneShotRequest,
) -> &'side LinkPoint {
    match request {
        OneShotRequest::OtherRunnerWatch
        | OneShotRequest::OtherRunnerBrowse => &side.other_runner,
        _ => &side.client,
    }
}

fn build_branch_browse(side: &LinkSide) -> Result<ClientMessage, String> {
    let repository = own_repository(side.host)?;
    let request = FileRequest::ListBranches { repository };
    Ok(ClientMessage::Browse { request })
}

fn build_message(
    side: &LinkSide,
    request: &OneShotRequest,
) -> Result<ClientMessage, String> {
    match request {
        OneShotRequest::OtherRunnerWatch => Ok(ClientMessage::Watch {
            run_id: side.shared_run,
        }),
        OneShotRequest::OtherRunnerBrowse | OneShotRequest::ClientBrowse => {
            build_branch_browse(side)
        }
        OneShotRequest::KeysFirst(keys) => Ok(ClientMessage::Terminal {
            request: TerminalRequest::TypeKeys { keys: keys.clone() },
        }),
        OneShotRequest::UnclaimedWatch(number) => Ok(ClientMessage::Watch {
            run_id: RunId(Uuid::from_u128(*number)),
        }),
    }
}

async fn ask_and_count_the_rest(
    side: &LinkSide,
    request: &OneShotRequest,
    read_delay: Duration,
) -> Result<(RunnerMessage, usize), String> {
    let message = build_message(side, request)?;
    let caller = choose_caller(side, request);
    let mut link = open_link(caller, side.host).await?;
    send_client_message(&mut link, &message).await?;
    tokio::time::sleep(read_delay).await;
    let reply = receive_message(&mut link).await?;
    let later_frames = count_frames_until_end(&mut link).await?;
    Ok((reply, later_frames))
}

fn ask_now(
    side: &LinkSide,
    request: &OneShotRequest,
) -> Result<(RunnerMessage, usize), String> {
    let asking = ask_and_count_the_rest(side, request, Duration::ZERO);
    side.runtime.block_on(asking)
}

async fn post_and_hear_it(
    desk: &LiveDesk,
    text: &str,
) -> Result<Vec<RunnerMessage>, String> {
    let mut link = desk.watch().await?;
    desk.post_chat(text).await?;
    let heard = wait_for_chat(&mut link, text).await?;
    close_link(link).await?;
    Ok(heard)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REFUSAL_CASES))]

    #[test]
    fn test_refuse_property_nothing_follows_a_refusal(
        request in refusing_request_strategy(),
    ) {
        let side = link_side().map_err(fail)?;

        let (reply, later_frames) = ask_now(side, &request).map_err(fail)?;

        let is_refused = matches!(reply, RunnerMessage::Refused { .. });
        prop_assert!(is_refused, "{:?}", reply);
        prop_assert_eq!(later_frames, 0);
    }

    #[test]
    fn test_finish_with_property_every_one_shot_request_ends_after_one(
        request in one_shot_request_strategy(),
    ) {
        let side = link_side().map_err(fail)?;

        let (reply, later_frames) = ask_now(side, &request).map_err(fail)?;

        let is_final = matches!(
            reply,
            RunnerMessage::Refused { .. } | RunnerMessage::Answered { .. }
        );
        prop_assert!(is_final, "{:?}", reply);
        prop_assert_eq!(later_frames, 0);
    }

    #[test]
    fn test_send_message_property_a_watcher_first_hears_accepted(
        watch_count in 1_usize..4,
    ) {
        let side = link_side().map_err(fail)?;

        let watched = side.runtime.block_on(async {
            for _ in 0..watch_count {
                let link = watch(side, side.shared_run).await?;
                close_link(link).await?;
            }
            Ok::<(), String>(())
        });

        prop_assert_eq!(watched, Ok(()));
    }

    #[test]
    fn test_send_message_property_every_frame_to_a_watcher_is_events(
        generated in "[a-z ]{0,20}",
    ) {
        let desk = live_desk().map_err(fail)?;
        let text = unique_text(&generated);

        let heard = desk
            .runtime
            .block_on(post_and_hear_it(desk, &text))
            .map_err(fail)?;

        for message in &heard {
            let is_events = matches!(message, RunnerMessage::Events { .. });
            prop_assert!(is_events, "{:?}", message);
        }
    }

    #[test]
    fn test_send_message_property_chat_text_survives_the_link(
        generated in "\\PC{0,40}",
    ) {
        let desk = live_desk().map_err(fail)?;
        let text = unique_text(&generated);

        let heard = desk
            .runtime
            .block_on(post_and_hear_it(desk, &text))
            .map_err(fail)?;

        let last_heard = heard.last();
        let carries_the_text =
            last_heard.is_some_and(|message| has_chat(message, &text));
        prop_assert!(carries_the_text, "{:?}", last_heard);
    }
}
