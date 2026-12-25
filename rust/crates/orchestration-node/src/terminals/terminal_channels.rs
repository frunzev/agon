use tokio::sync::{mpsc, oneshot};

use crate::live_link_messages::TerminalRequest;

const WAITING_REQUEST_LIMIT: usize = 32;
const WAITING_TEXT_LIMIT: usize = 64;

#[derive(Debug)]
pub(crate) struct TerminalChannels {
    pub(crate) requests: mpsc::Sender<TerminalRequest>,
    pub(crate) texts: mpsc::Receiver<String>,
    pub(crate) problem: oneshot::Receiver<String>,
    pub(crate) keeps_open: oneshot::Sender<()>,
}

#[derive(Debug)]
pub(crate) struct TerminalFarEnd {
    pub(crate) requests: mpsc::Receiver<TerminalRequest>,
    pub(crate) texts: mpsc::Sender<String>,
    pub(crate) problem: oneshot::Sender<String>,
    pub(crate) closed: oneshot::Receiver<()>,
}

pub(crate) fn create_terminal_channels() -> (TerminalChannels, TerminalFarEnd)
{
    let (requests, taken_requests) = mpsc::channel(WAITING_REQUEST_LIMIT);
    let (sent_texts, texts) = mpsc::channel(WAITING_TEXT_LIMIT);
    let (sent_problem, problem) = oneshot::channel();
    let (keeps_open, closed) = oneshot::channel();
    let near_end = TerminalChannels {
        requests,
        texts,
        problem,
        keeps_open,
    };
    let far_end = TerminalFarEnd {
        requests: taken_requests,
        texts: sent_texts,
        problem: sent_problem,
        closed,
    };
    (near_end, far_end)
}
