use std::collections::BTreeMap;
use std::mem::take;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use agon_shared::ids::RunId;
use chrono::{DateTime, Utc};
use serde::Serialize;
use tokio::sync::Notify;
use tokio::task::JoinHandle;

use crate::devices::{
    NodeError, PeerLink, PeerLinkReceiver, PeerLinkSender, RunnerLink,
};

use crate::tasks::features::run_task::is_connected;
use crate::tasks::shared::{RunEvent, RunnerMessage, decode_link_message};

pub type WatchTable = Arc<Mutex<BTreeMap<RunId, WatchState>>>;
pub(crate) type LinkReport = (RunnerLink, Option<DateTime<Utc>>);

const MOST_UNDELIVERED_BYTES: usize = 4 * 1024 * 1024;
const OTHER_ANSWER_DURING_WATCH: &str =
    "the runner sent files or a terminal during a watch";

#[derive(Debug)]
pub struct WatchState {
    link: RunnerLink,
    link_lost_at: Option<DateTime<Utc>>,
    problem: Option<String>,
    undelivered: Vec<RunEvent>,
    undelivered_bytes: usize,
    delivery: Arc<Notify>,
    sender: Option<PeerLinkSender>,
    reader: Option<JoinHandle<()>>,
    rests_since_change: Option<u64>,
}

#[derive(Debug, Serialize)]
pub(crate) struct WatchView {
    link: RunnerLink,
    link_lost_at: Option<DateTime<Utc>>,
    problem: Option<String>,
    events: Vec<RunEvent>,
}

#[derive(Debug, Default)]
pub struct LiveWatches {
    table: WatchTable,
    change_count: AtomicU64,
}

impl WatchState {
    fn unreachable() -> Self {
        Self {
            link: RunnerLink::Unreachable,
            link_lost_at: None,
            problem: None,
            undelivered: Vec::new(),
            undelivered_bytes: 0,
            delivery: Arc::default(),
            sender: None,
            reader: None,
            rests_since_change: None,
        }
    }

    fn deliver_events(&mut self) -> Vec<RunEvent> {
        self.undelivered_bytes = 0;
        self.delivery.notify_one();
        take(&mut self.undelivered)
    }

    fn current_link(&self) -> RunnerLink {
        self.sender
            .as_ref()
            .map_or(self.link, PeerLinkSender::link_kind)
    }

    fn lose_link(&mut self, problem: Option<String>) {
        if is_connected(self.link) {
            self.link_lost_at = Some(Utc::now());
        }
        self.link = RunnerLink::Unreachable;
        self.sender = None;
        if let Some(reader) = self.reader.take() {
            reader.abort();
        }
        self.problem = problem;
    }

    fn is_read_by_current_task(&self) -> bool {
        let current_task = tokio::task::id();
        self.reader
            .as_ref()
            .is_some_and(|reader| reader.id() == current_task)
    }
}

impl LiveWatches {
    pub(crate) fn count_changes(&self) -> u64 {
        self.change_count.load(Ordering::SeqCst)
    }

    pub(crate) fn note_change(&self) {
        self.change_count.fetch_add(1, Ordering::SeqCst);
    }

    pub(crate) fn rest(&self, run_id: RunId, change_count: u64) {
        let mut table = lock_table(&self.table);
        let state =
            table.entry(run_id).or_insert_with(WatchState::unreachable);
        state.rests_since_change = Some(change_count);
    }

    pub(crate) fn is_settled(&self, run_id: RunId) -> bool {
        let change_count = self.count_changes();
        let table = lock_table(&self.table);
        table.get(&run_id).is_some_and(|state| {
            state.sender.is_some()
                || state.rests_since_change == Some(change_count)
        })
    }

    pub(crate) fn link_report(&self, run_id: RunId) -> Option<LinkReport> {
        let table = lock_table(&self.table);
        table
            .get(&run_id)
            .map(|state| (state.current_link(), state.link_lost_at))
    }

    pub(crate) fn take_view(&self, run_id: RunId) -> WatchView {
        let mut table = lock_table(&self.table);
        let state =
            table.entry(run_id).or_insert_with(WatchState::unreachable);
        WatchView {
            link: state.current_link(),
            link_lost_at: state.link_lost_at,
            problem: state.problem.clone(),
            events: state.deliver_events(),
        }
    }

    pub(crate) fn start(&self, run_id: RunId, link: PeerLink) {
        let mut table = lock_table(&self.table);
        let state =
            table.entry(run_id).or_insert_with(WatchState::unreachable);
        if state.sender.is_some() {
            return;
        }
        let PeerLink { sender, receiver } = link;
        let shared_table = Arc::clone(&self.table);
        state.link = sender.link_kind();
        state.link_lost_at = None;
        state.problem = None;
        state.sender = Some(sender);
        let reading = read_host_messages(shared_table, run_id, receiver);
        state.reader = Some(tokio::spawn(reading));
    }

    pub(crate) fn record_unreachable(
        &self,
        run_id: RunId,
        problem: &NodeError,
    ) {
        let mut table = lock_table(&self.table);
        let state =
            table.entry(run_id).or_insert_with(WatchState::unreachable);
        state.lose_link(Some(problem.to_string()));
    }

    pub(crate) fn stop(&self, run_id: RunId) {
        let removed = lock_table(&self.table).remove(&run_id);
        let reader = removed.and_then(|state| state.reader);
        if let Some(reader) = reader {
            reader.abort();
        }
    }
}

async fn read_host_messages(
    table: WatchTable,
    run_id: RunId,
    mut receiver: PeerLinkReceiver,
) {
    let ending_problem = loop {
        wait_for_room(&table, run_id).await;
        let frame = match receiver.receive_frame().await {
            Ok(Some(frame)) => frame,
            Ok(None) => break None,
            Err(problem) => break Some(problem.to_string()),
        };
        match decode_link_message::<RunnerMessage>(&frame) {
            Ok(RunnerMessage::Events { events }) => {
                append_events(&table, run_id, events, frame.len());
            }
            Ok(RunnerMessage::Accepted) => {}
            Ok(RunnerMessage::Refused { reason }) => break Some(reason),
            Ok(
                RunnerMessage::Answered { .. }
                | RunnerMessage::TerminalText { .. },
            ) => {
                break Some(OTHER_ANSWER_DURING_WATCH.to_owned());
            }
            Err(problem) => break Some(problem.to_string()),
        }
    };
    let mut locked_table = lock_table(&table);
    if let Some(state) = locked_table.get_mut(&run_id)
        && state.is_read_by_current_task()
    {
        state.lose_link(ending_problem);
    }
}

async fn wait_for_room(table: &WatchTable, run_id: RunId) {
    while let Some(delivery) = find_awaited_delivery(table, run_id) {
        delivery.notified().await;
    }
}

fn find_awaited_delivery(
    table: &WatchTable,
    run_id: RunId,
) -> Option<Arc<Notify>> {
    let locked_table = lock_table(table);
    let state = locked_table.get(&run_id)?;
    let is_full = state.undelivered_bytes >= MOST_UNDELIVERED_BYTES;
    is_full.then(|| Arc::clone(&state.delivery))
}

fn append_events(
    table: &WatchTable,
    run_id: RunId,
    events: Vec<RunEvent>,
    byte_count: usize,
) {
    let mut locked_table = lock_table(table);
    if let Some(state) = locked_table.get_mut(&run_id)
        && state.is_read_by_current_task()
    {
        state.undelivered.extend(events);
        state.undelivered_bytes += byte_count;
    }
}

fn lock_table(
    table: &WatchTable,
) -> MutexGuard<'_, BTreeMap<RunId, WatchState>> {
    table.lock().unwrap_or_else(PoisonError::into_inner)
}
