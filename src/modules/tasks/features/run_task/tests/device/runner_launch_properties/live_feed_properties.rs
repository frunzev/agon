use agon_modules::devices::PeerLink;
use proptest::prelude::*;

use crate::run_task::device::runner_host_properties::live_desk::{
    LiveDesk, live_desk, unique_text,
};
use crate::run_task::device::runner_host_properties::live_link_steps::{
    close_link, wait_for_chat,
};
use crate::support::property_failure::fail;

const FEED_CASES: u32 = 2;
const MOST_WATCHERS: usize = 4;
const MOST_ROUNDS: usize = 3;

async fn open_watchers(
    desk: &LiveDesk,
    watcher_count: usize,
) -> Result<Vec<PeerLink>, String> {
    let mut links = Vec::new();
    for _ in 0..watcher_count {
        links.push(desk.watch().await?);
    }
    Ok(links)
}

async fn close_all(links: Vec<PeerLink>) -> Result<(), String> {
    for link in links {
        close_link(link).await?;
    }
    Ok(())
}

async fn every_watcher_hears(
    desk: &LiveDesk,
    watcher_count: usize,
    text: &str,
) -> Result<usize, String> {
    let mut links = open_watchers(desk, watcher_count).await?;
    desk.post_chat(text).await?;
    let mut hearing_count = 0;
    for link in &mut links {
        wait_for_chat(link, text).await?;
        hearing_count += 1;
    }
    close_all(links).await?;
    Ok(hearing_count)
}

async fn hear_after_rounds_of_leavers(
    desk: &LiveDesk,
    rounds: usize,
    text: &str,
) -> Result<(), String> {
    let mut staying = desk.watch().await?;
    for round in 0..rounds {
        let leavers = open_watchers(desk, round + 1).await?;
        close_all(leavers).await?;
    }
    desk.post_chat(text).await?;
    wait_for_chat(&mut staying, text).await?;
    close_link(staying).await
}

async fn hear_after_dropped_watchers(
    desk: &LiveDesk,
    dropped_count: usize,
    text: &str,
) -> Result<(), String> {
    let dropped = open_watchers(desk, dropped_count).await?;
    drop(dropped);
    let mut staying = desk.watch().await?;
    desk.post_chat(text).await?;
    wait_for_chat(&mut staying, text).await?;
    close_link(staying).await
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(FEED_CASES))]

    #[test]
    fn test_lock_live_watchers_property_every_watcher_hears_a_chat(
        watcher_count in 2..=MOST_WATCHERS,
        generated in "[a-z ]{0,20}",
    ) {
        let desk = live_desk().map_err(fail)?;
        let text = unique_text(&generated);

        let heard = desk
            .runtime
            .block_on(every_watcher_hears(desk, watcher_count, &text));

        prop_assert_eq!(heard, Ok(watcher_count));
    }

    #[test]
    fn test_lock_live_watchers_property_leavers_never_starve_a_stayer(
        rounds in 1..=MOST_ROUNDS,
        generated in "[a-z ]{0,20}",
    ) {
        let desk = live_desk().map_err(fail)?;
        let text = unique_text(&generated);

        let heard = desk
            .runtime
            .block_on(hear_after_rounds_of_leavers(desk, rounds, &text));

        prop_assert_eq!(heard, Ok(()));
    }

    #[test]
    fn test_lock_live_watchers_property_dropped_links_never_block_posts(
        dropped_count in 1..=MOST_WATCHERS,
        generated in "[a-z ]{0,20}",
    ) {
        let desk = live_desk().map_err(fail)?;
        let text = unique_text(&generated);

        let heard = desk
            .runtime
            .block_on(hear_after_dropped_watchers(desk, dropped_count, &text));

        prop_assert_eq!(heard, Ok(()));
    }
}
