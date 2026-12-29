use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use chrono::{DateTime, Utc};
use orchestration_api::work::RunEvent;
use orchestration_core::device::RunnerLink;
use orchestration_core::identifiers::RunId;
use orchestration_core::run_links::is_connected;
use orchestration_p2p::peer_link::{
    PeerLink, PeerLinkReceiver, PeerLinkSender,
};
use serde::Serialize;
use tokio::task::JoinHandle;

use crate::live_link_messages::{RunnerMessage, decode_link_message};
use crate::node_error::NodeError;

type WatchTable = Arc<Mutex<BTreeMap<RunId, WatchState>>>;
pub(crate) type LinkReport = (RunnerLink, Option<DateTime<Utc>>);

const OTHER_ANSWER_DURING_WATCH: &str =
    "the runner sent files or a terminal during a watch";

#[derive(Debug)]
struct WatchState {
    link: RunnerLink,
    link_lost_at: Option<DateTime<Utc>>,
    problem: Option<String>,
    undelivered: Vec<RunEvent>,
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
pub(crate) struct LiveWatches {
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
            sender: None,
            reader: None,
            rests_since_change: None,
        }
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
            events: std::mem::take(&mut state.undelivered),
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
        let frame = match receiver.receive_frame().await {
            Ok(Some(frame)) => frame,
            Ok(None) => break None,
            Err(problem) => break Some(problem.to_string()),
        };
        match decode_link_message::<RunnerMessage>(&frame) {
            Ok(RunnerMessage::Events { events }) => {
                append_events(&table, run_id, events);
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

fn append_events(table: &WatchTable, run_id: RunId, events: Vec<RunEvent>) {
    let mut locked_table = lock_table(table);
    if let Some(state) = locked_table.get_mut(&run_id)
        && state.is_read_by_current_task()
    {
        state.undelivered.extend(events);
    }
}

fn lock_table(
    table: &WatchTable,
) -> MutexGuard<'_, BTreeMap<RunId, WatchState>> {
    table.lock().unwrap_or_else(PoisonError::into_inner)
}
