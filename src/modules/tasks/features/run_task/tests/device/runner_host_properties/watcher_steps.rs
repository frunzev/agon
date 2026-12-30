use agon_modules::devices::PeerLink;
use agon_shared::ids::RunId;
use chrono::{DateTime, Utc};
use serde_json::Value;

use crate::run_task::device::runner_host_properties::live_link_steps::{
    LinkSide, close_link, watch,
};
use crate::run_task::device::runner_host_properties::run_view_steps::{
    LOST_AT_FIELD, wait_for_server_link,
};
use crate::support::error_description::describe;
use crate::support::node_runtime_properties::watch_desk::{
    LOCAL_NETWORK_LINK, UNREACHABLE_LINK,
};

pub fn open_watchers_of(
    side: &LinkSide,
    run_id: RunId,
    watcher_count: usize,
) -> Result<Vec<PeerLink>, String> {
    side.runtime.block_on(async {
        let mut links = Vec::new();
        for _ in 0..watcher_count {
            links.push(watch(side, run_id).await?);
        }
        Ok(links)
    })
}

pub fn open_watchers(
    side: &LinkSide,
    watcher_count: usize,
) -> Result<Vec<PeerLink>, String> {
    open_watchers_of(side, side.lone_run, watcher_count)
}

pub fn close_watchers(
    side: &LinkSide,
    links: Vec<PeerLink>,
) -> Result<(), String> {
    side.runtime.block_on(async {
        for link in links {
            close_link(link).await?;
        }
        Ok(())
    })
}

pub fn link_and_wait(
    side: &LinkSide,
    watcher_count: usize,
) -> Result<Vec<PeerLink>, String> {
    let links = open_watchers(side, watcher_count)?;
    wait_for_server_link(side.host, side.lone_run, LOCAL_NETWORK_LINK)?;
    Ok(links)
}

pub fn unlink_and_wait(
    side: &LinkSide,
    links: Vec<PeerLink>,
) -> Result<Value, String> {
    close_watchers(side, links)?;
    wait_for_server_link(side.host, side.lone_run, UNREACHABLE_LINK)
}

pub fn read_lost_at(run: &Value) -> Result<DateTime<Utc>, String> {
    serde_json::from_value(run[LOST_AT_FIELD].clone()).map_err(describe)
}
