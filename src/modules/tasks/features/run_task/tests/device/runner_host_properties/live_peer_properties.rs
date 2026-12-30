use agon_modules::tasks::{ClientMessage, RunnerMessage, decode_link_message};
use agon_shared::ids::RunId;
use proptest::collection::vec;
use proptest::prelude::*;
use uuid::Uuid;

use crate::run_task::device::runner_host_properties::live_link_steps::{
    LinkSide, ask, close_link, link_side, open_link, receive_message,
    send_frame, watch,
};
use crate::support::error_description::describe;
use crate::support::property_failure::fail;

const PEER_CASES: u32 = 1;
const MOST_LINKS: usize = 5;
const MOST_GARBAGE_BYTES: usize = 64;
const MALFORMED_START: &str = "the live link message could not be read: ";

fn unclaimed_watch(number: u128) -> ClientMessage {
    ClientMessage::Watch {
        run_id: RunId(Uuid::from_u128(number)),
    }
}

fn unclaimed_refusal(number: u128) -> RunnerMessage {
    let run_text = Uuid::from_u128(number).to_string();
    RunnerMessage::Refused {
        reason: format!("claimed run {run_text} was not found"),
    }
}

fn is_undecodable(bytes: &[u8]) -> bool {
    decode_link_message::<ClientMessage>(bytes).is_err()
}

fn check_every_run_is_unclaimed(
    replies: &[RunnerMessage],
    numbers: &[u128],
) -> Result<(), TestCaseError> {
    prop_assert_eq!(replies.len(), numbers.len());
    for (reply, number) in replies.iter().zip(numbers) {
        prop_assert_eq!(reply, &unclaimed_refusal(*number));
    }
    Ok(())
}

async fn ask_all_at_once(
    side: &'static LinkSide,
    numbers: &[u128],
) -> Result<Vec<RunnerMessage>, String> {
    let mut askings = Vec::new();
    for number in numbers {
        let message = unclaimed_watch(*number);
        let asking =
            async move { ask(&side.client, side.host, &message).await };
        askings.push(tokio::spawn(asking));
    }
    let mut replies = Vec::new();
    for asking in askings {
        replies.push(asking.await.map_err(describe)??);
    }
    Ok(replies)
}

async fn send_garbage(
    side: &LinkSide,
    bytes: &[u8],
) -> Result<RunnerMessage, String> {
    let mut link = open_link(&side.client, side.host).await?;
    send_frame(&mut link, bytes).await?;
    receive_message(&mut link).await
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PEER_CASES))]

    #[test]
    fn test_start_live_host_property_answers_links_at_once(
        numbers in vec(any::<u128>(), 2..=MOST_LINKS),
    ) {
        let side = link_side().map_err(fail)?;

        let replies = side
            .runtime
            .block_on(ask_all_at_once(side, &numbers))
            .map_err(fail)?;

        check_every_run_is_unclaimed(&replies, &numbers)?;
    }

    #[test]
    fn test_serve_peer_property_a_client_watch_is_accepted(
        watch_count in 1_usize..3,
    ) {
        let side = link_side().map_err(fail)?;

        let watched = side.runtime.block_on(async {
            let mut links = Vec::new();
            for _ in 0..watch_count {
                links.push(watch(side, side.shared_run).await?);
            }
            for link in links {
                close_link(link).await?;
            }
            Ok::<(), String>(())
        });

        prop_assert_eq!(watched, Ok(()));
    }

    #[test]
    fn test_read_first_message_property_undecodable_frames_are_refused(
        bytes in vec(any::<u8>(), 0..MOST_GARBAGE_BYTES)
            .prop_filter("undecodable", |bytes| is_undecodable(bytes)),
    ) {
        let side = link_side().map_err(fail)?;

        let reply = side
            .runtime
            .block_on(send_garbage(side, &bytes))
            .map_err(fail)?;

        let RunnerMessage::Refused { reason } = reply else {
            return Err(fail(format!("not refused: {reply:?}")));
        };
        prop_assert!(reason.starts_with(MALFORMED_START), "{}", reason);
    }
}
