use agon_modules::tasks::{ClientMessage, RunnerMessage};
use agon_shared::ids::RunId;
use chrono::Utc;
use proptest::prelude::*;
use uuid::Uuid;

use crate::run_task::device::runner_host_properties::live_link_steps::{
    LinkSide, ask, count_frames_until_end, link_side, open_link,
    receive_message, send_client_message,
};
use crate::run_task::device::runner_host_properties::watcher_steps::{
    link_and_wait, read_lost_at, unlink_and_wait,
};
use crate::support::property_failure::fail;

const LINK_CASES: u32 = 1;
const MOST_WATCHERS: usize = 3;
const UNTRUSTED_WATCHER_REASON: &str =
    "the peer is not a trusted client of this run's workspace";

async fn watch_as_another_runner(
    side: &LinkSide,
) -> Result<(RunnerMessage, usize), String> {
    let mut link = open_link(&side.other_runner, side.host).await?;
    let watch_request = ClientMessage::Watch {
        run_id: side.shared_run,
    };
    send_client_message(&mut link, &watch_request).await?;
    let reply = receive_message(&mut link).await?;
    let later_frames = count_frames_until_end(&mut link).await?;
    Ok((reply, later_frames))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(LINK_CASES))]

    #[test]
    fn test_serve_watcher_property_an_unclaimed_run_is_never_accepted(
        number in any::<u128>(),
    ) {
        let side = link_side().map_err(fail)?;
        let watch_request = ClientMessage::Watch {
            run_id: RunId(Uuid::from_u128(number)),
        };

        let reply = side
            .runtime
            .block_on(ask(&side.client, side.host, &watch_request))
            .map_err(fail)?;

        let is_refused = matches!(reply, RunnerMessage::Refused { .. });
        prop_assert!(is_refused, "{:?}", reply);
    }

    #[test]
    fn test_serve_watcher_property_another_runner_is_refused_and_let_go(
        ask_count in 1_usize..3,
    ) {
        let side = link_side().map_err(fail)?;

        for _ in 0..ask_count {
            let (reply, later_frames) = side
                .runtime
                .block_on(watch_as_another_runner(side))
                .map_err(fail)?;

            let expected = RunnerMessage::Refused {
                reason: UNTRUSTED_WATCHER_REASON.to_owned(),
            };
            prop_assert_eq!(reply, expected);
            prop_assert_eq!(later_frames, 0);
        }
    }

    #[test]
    fn test_post_link_change_property_a_lost_link_records_when(
        watcher_count in 1..=MOST_WATCHERS,
    ) {
        let side = link_side().map_err(fail)?;
        let _turn = side.take_lone_run_turn();
        let links = link_and_wait(side, watcher_count).map_err(fail)?;
        let before_loss = Utc::now();

        let run = unlink_and_wait(side, links).map_err(fail)?;
        let after_loss = Utc::now();

        let lost_at = read_lost_at(&run).map_err(fail)?;
        prop_assert!(before_loss <= lost_at, "{} {}", before_loss, lost_at);
        prop_assert!(lost_at <= after_loss, "{} {}", lost_at, after_loss);
    }
}
