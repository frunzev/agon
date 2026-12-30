use agon_modules::tasks::{
    ClientMessage, FileRequest, decode_link_message, encode_link_message,
};
use proptest::collection::vec;
use proptest::prelude::*;

use crate::run_task::device::runner_host_properties::live_desk::{
    LiveDesk, live_desk, unique_text,
};
use crate::run_task::device::runner_host_properties::live_link_steps::{
    LinkSide, close_link, collect_frames_until_end, count_frames_until_end,
    link_side, read_chat_texts, send_frame, wait_for_chat, watch,
};
use crate::support::error_description::describe;
use crate::support::property_failure::fail;
use crate::support::runner_bridge_properties::file_host_steps::own_repository;

const WATCH_CASES: u32 = 1;
const MOST_CHATS: usize = 4;
const MOST_GARBAGE_BYTES: usize = 48;
const LONG_TEXT_LENGTH: usize = 64 * 1024;
const MORE_THAN_CAN_WAIT: usize = 110;

async fn hear_in_order(
    desk: &LiveDesk,
    texts: &[String],
) -> Result<Vec<String>, String> {
    let mut link = desk.watch().await?;
    for text in texts {
        desk.post_chat(text).await?;
    }
    let last_text = texts.last().ok_or("no chat was posted")?;
    let heard = wait_for_chat(&mut link, last_text).await?;
    close_link(link).await?;
    let mut heard_texts = Vec::new();
    for message in &heard {
        for heard_text in read_chat_texts(message) {
            if texts.contains(&heard_text) {
                heard_texts.push(heard_text);
            }
        }
    }
    Ok(heard_texts)
}

async fn end_after_frame(
    side: &LinkSide,
    frame: &[u8],
) -> Result<usize, String> {
    let mut link = watch(side, side.shared_run).await?;
    send_frame(&mut link, frame).await?;
    count_frames_until_end(&mut link).await
}

async fn hear_after_a_pause(
    desk: &LiveDesk,
    texts: &[String],
) -> Result<Vec<String>, String> {
    let mut link = desk.watch().await?;
    for text in texts {
        desk.post_chat(text).await?;
    }
    let mut heard_texts = Vec::new();
    for frame in collect_frames_until_end(&mut link).await? {
        let message = decode_link_message(&frame).map_err(describe)?;
        for heard_text in read_chat_texts(&message) {
            if texts.contains(&heard_text) {
                heard_texts.push(heard_text);
            }
        }
    }
    Ok(heard_texts)
}

fn build_second_requests(
    side: &LinkSide,
) -> Result<Vec<ClientMessage>, String> {
    let repository = own_repository(side.host)?;
    let browse = ClientMessage::Browse {
        request: FileRequest::ListBranches { repository },
    };
    let watch_again = ClientMessage::Watch {
        run_id: side.shared_run,
    };
    Ok(vec![browse, watch_again])
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(WATCH_CASES))]

    #[test]
    fn test_forward_live_updates_property_chats_arrive_in_order(
        generated in vec("[a-z]{0,8}", 2..=MOST_CHATS),
    ) {
        let desk = live_desk().map_err(fail)?;
        let mut texts = Vec::new();
        for piece in &generated {
            texts.push(unique_text(piece));
        }

        let heard_texts = desk
            .runtime
            .block_on(hear_in_order(desk, &texts))
            .map_err(fail)?;

        prop_assert_eq!(heard_texts, texts);
    }

    #[test]
    fn test_keeps_up_property_a_slow_watcher_is_let_go_and_misses_the_end(
        letter in "[a-z]",
    ) {
        let desk = live_desk().map_err(fail)?;
        let mut texts = Vec::new();
        for _ in 0..MORE_THAN_CAN_WAIT {
            texts.push(unique_text(&letter.repeat(LONG_TEXT_LENGTH)));
        }

        let heard_texts = desk
            .runtime
            .block_on(hear_after_a_pause(desk, &texts))
            .map_err(fail)?;

        prop_assert!(heard_texts.len() < texts.len());
        prop_assert_eq!(&heard_texts[..], &texts[..heard_texts.len()]);
    }

    #[test]
    fn test_serve_watcher_property_a_second_request_ends_the_watch(
        is_browse in any::<bool>(),
    ) {
        let side = link_side().map_err(fail)?;
        let requests = build_second_requests(side).map_err(fail)?;
        let request = if is_browse { &requests[0] } else { &requests[1] };
        let frame = encode_link_message(request).map_err(fail)?;

        let ended = side.runtime.block_on(end_after_frame(side, &frame));

        prop_assert!(ended.is_ok(), "{:?}", ended);
    }

    #[test]
    fn test_serve_watcher_property_garbage_ends_the_watch(
        bytes in vec(any::<u8>(), 0..MOST_GARBAGE_BYTES).prop_filter(
            "undecodable",
            |bytes| decode_link_message::<ClientMessage>(bytes).is_err(),
        ),
    ) {
        let side = link_side().map_err(fail)?;

        let ended = side.runtime.block_on(end_after_frame(side, &bytes));

        prop_assert!(ended.is_ok(), "{:?}", ended);
    }
}
