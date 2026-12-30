use std::sync::LazyLock;

use agon_modules::tasks::RunnerMessage;
use proptest::prelude::*;
use proptest::sample::Index;
use uuid::Uuid;

use crate::run_task::device::runner_host_properties::live_desk::{
    LiveDesk, live_desk,
};
use crate::run_task::device::runner_host_properties::live_link_steps::{
    close_link, read_chat_texts, wait_for_chat,
};
use crate::support::property_failure::fail;

const LAG_CASES: u32 = 1;
const FILLER_CHAT_COUNT: usize = 4;
const FILLER_CHAT_BYTES: usize = 512 * 1024;
const SMALL_CHAT_COUNT: usize = 28;

#[derive(Debug)]
struct Flood {
    texts: Vec<String>,
    paused_heard: Vec<String>,
    reader_heard: Vec<String>,
}

static FLOOD: LazyLock<Result<Flood, String>> = LazyLock::new(run_flood);

fn build_flood_texts() -> Vec<String> {
    let flood_mark = Uuid::new_v4();
    let filler = "f".repeat(FILLER_CHAT_BYTES);
    let mut texts = Vec::new();
    for index in 0..FILLER_CHAT_COUNT {
        texts.push(format!("{flood_mark} filler {index} {filler}"));
    }
    for index in 0..SMALL_CHAT_COUNT {
        texts.push(format!("{flood_mark} small {index}"));
    }
    texts
}

fn keep_flood_texts(heard: &[RunnerMessage], texts: &[String]) -> Vec<String> {
    let mut flood_texts = Vec::new();
    for message in heard {
        for text in read_chat_texts(message) {
            if texts.contains(&text) {
                flood_texts.push(text);
            }
        }
    }
    flood_texts
}

async fn flood_a_paused_watcher(
    desk: &LiveDesk,
    texts: Vec<String>,
) -> Result<Flood, String> {
    let mut paused = desk.watch().await?;
    let mut reader = desk.watch().await?;
    for text in &texts {
        desk.post_chat(text).await?;
    }
    let last_text = texts.last().cloned().unwrap_or_default();
    let reader_messages = wait_for_chat(&mut reader, &last_text).await?;
    let paused_messages = wait_for_chat(&mut paused, &last_text).await?;
    close_link(reader).await?;
    close_link(paused).await?;
    Ok(Flood {
        paused_heard: keep_flood_texts(&paused_messages, &texts),
        reader_heard: keep_flood_texts(&reader_messages, &texts),
        texts,
    })
}

fn run_flood() -> Result<Flood, String> {
    let desk = live_desk()?;
    let texts = build_flood_texts();
    desk.runtime.block_on(flood_a_paused_watcher(desk, texts))
}

fn read_flood_at(
    position: Index,
) -> Result<(&'static Flood, usize), TestCaseError> {
    let flood = FLOOD.as_ref().map_err(fail)?;
    let index = position.index(flood.texts.len());
    Ok((flood, index))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(LAG_CASES))]

    #[test]
    fn test_forward_live_updates_property_paused_and_reading_hear_alike(
        position in any::<Index>(),
    ) {
        let (flood, index) = read_flood_at(position)?;

        prop_assert_eq!(flood.paused_heard.len(), flood.reader_heard.len());
        let heard = flood.paused_heard.get(index);
        prop_assert!(heard == flood.reader_heard.get(index));
    }
}
