use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use orchestration_core::terminal_screen::{
    TerminalCursor, TerminalScreen, TerminalSize,
};
use serde::{Deserialize, Serialize};
use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::timeout;
use uuid::Uuid;

use super::terminal_channels::TerminalChannels;
use super::terminal_limits::check_terminal_request;
use crate::live_link_messages::TerminalRequest;
use crate::node_error::NodeError;

const LONGEST_READ_WAIT: Duration = Duration::from_secs(2);

type TerminalTable = Arc<Mutex<BTreeMap<TerminalId, OpenTerminal>>>;

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(transparent)]
pub(crate) struct TerminalId(Uuid);

#[derive(Debug, Serialize)]
pub(crate) struct TerminalView {
    lines: Vec<String>,
    cursor: TerminalCursor,
    version: u64,
    is_open: bool,
    problem: Option<String>,
}

#[derive(Debug)]
struct TerminalLine {
    requests: mpsc::Sender<TerminalRequest>,
    _keeps_open: oneshot::Sender<()>,
}

#[derive(Debug)]
struct OpenTerminal {
    screen: TerminalScreen,
    version: watch::Sender<u64>,
    line: Option<TerminalLine>,
    problem: Option<String>,
}

#[derive(Debug, Default)]
pub(crate) struct OpenTerminals {
    table: TerminalTable,
}

impl OpenTerminal {
    fn view(&self) -> TerminalView {
        TerminalView {
            lines: self.screen.lines(),
            cursor: self.screen.cursor(),
            version: *self.version.borrow(),
            is_open: self.line.is_some(),
            problem: self.problem.clone(),
        }
    }

    fn announce_change(&self) {
        self.version.send_modify(|version| *version += 1);
    }
}

impl OpenTerminals {
    pub(crate) fn keep(
        &self,
        size: TerminalSize,
        channels: TerminalChannels,
    ) -> TerminalId {
        let terminal_id = TerminalId(Uuid::new_v4());
        let terminal = OpenTerminal {
            screen: TerminalScreen::new(size),
            version: watch::Sender::new(1),
            line: Some(TerminalLine {
                requests: channels.requests,
                _keeps_open: channels.keeps_open,
            }),
            problem: None,
        };
        lock_table(&self.table).insert(terminal_id, terminal);
        tokio::spawn(follow_terminal(
            Arc::clone(&self.table),
            terminal_id,
            channels.texts,
            channels.problem,
        ));
        terminal_id
    }

    pub(crate) async fn read_newer_than(
        &self,
        terminal_id: TerminalId,
        seen_version: u64,
    ) -> Result<TerminalView, NodeError> {
        let mut versions = {
            let table = lock_table(&self.table);
            find_terminal(&table, terminal_id)?.version.subscribe()
        };
        let newer = versions.wait_for(|version| *version > seen_version);
        let _is_newer = timeout(LONGEST_READ_WAIT, newer).await.is_ok();
        let table = lock_table(&self.table);
        Ok(find_terminal(&table, terminal_id)?.view())
    }

    pub(crate) async fn send(
        &self,
        terminal_id: TerminalId,
        request: TerminalRequest,
    ) -> Result<(), NodeError> {
        check_terminal_request(&request)?;
        let requests = {
            let mut table = lock_table(&self.table);
            let terminal = table
                .get_mut(&terminal_id)
                .ok_or(NodeError::NoOpenTerminal)?;
            let line =
                terminal.line.as_ref().ok_or(NodeError::NoOpenTerminal)?;
            let requests = line.requests.clone();
            if let TerminalRequest::Resize { size } = &request {
                terminal.screen.resize(*size);
                terminal.announce_change();
            }
            requests
        };
        requests
            .send(request)
            .await
            .map_err(|_| NodeError::NoOpenTerminal)
    }

    pub(crate) fn close(&self, terminal_id: TerminalId) {
        lock_table(&self.table).remove(&terminal_id);
    }
}

async fn follow_terminal(
    table: TerminalTable,
    terminal_id: TerminalId,
    mut texts: mpsc::Receiver<String>,
    problem: oneshot::Receiver<String>,
) {
    while let Some(text) = texts.recv().await {
        let mut locked_table = lock_table(&table);
        let Some(terminal) = locked_table.get_mut(&terminal_id) else {
            return;
        };
        terminal.screen.feed(&text);
        terminal.announce_change();
    }

    let ending_problem = problem.await.ok();
    let mut locked_table = lock_table(&table);
    if let Some(terminal) = locked_table.get_mut(&terminal_id) {
        terminal.line = None;
        terminal.problem = ending_problem;
        terminal.announce_change();
    }
}

fn find_terminal(
    table: &BTreeMap<TerminalId, OpenTerminal>,
    terminal_id: TerminalId,
) -> Result<&OpenTerminal, NodeError> {
    table.get(&terminal_id).ok_or(NodeError::NoOpenTerminal)
}

fn lock_table(
    table: &TerminalTable,
) -> MutexGuard<'_, BTreeMap<TerminalId, OpenTerminal>> {
    table.lock().unwrap_or_else(PoisonError::into_inner)
}
