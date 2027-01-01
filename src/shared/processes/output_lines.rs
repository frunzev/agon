use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

use tokio::sync::mpsc::{
    UnboundedReceiver, UnboundedSender, unbounded_channel,
};

const MOST_WAITING_BYTES: usize = 64 * 1024 * 1024;

#[derive(Debug, Default)]
struct WaitingBytes {
    count: Mutex<usize>,
    has_room: Condvar,
}

impl WaitingBytes {
    fn lock(&self) -> MutexGuard<'_, usize> {
        self.count.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn release(&self, byte_count: usize) {
        let mut waiting_count = self.lock();
        *waiting_count = waiting_count.saturating_sub(byte_count);
        self.has_room.notify_all();
    }
}

#[derive(Clone, Debug)]
pub struct OutputSender {
    lines: UnboundedSender<String>,
    waiting: Arc<WaitingBytes>,
}

#[derive(Debug)]
pub struct OutputLines {
    lines: UnboundedReceiver<String>,
    waiting: Arc<WaitingBytes>,
}

#[must_use]
pub fn open_output_channel() -> (OutputSender, OutputLines) {
    let (sender, receiver) = unbounded_channel();
    let waiting = Arc::new(WaitingBytes::default());
    let output_sender = OutputSender {
        lines: sender,
        waiting: Arc::clone(&waiting),
    };
    let output_lines = OutputLines {
        lines: receiver,
        waiting,
    };
    (output_sender, output_lines)
}

impl OutputSender {
    #[must_use]
    pub fn send(&self, line: String) -> bool {
        let mut waiting_count = self.waiting.lock();
        while *waiting_count >= MOST_WAITING_BYTES && !self.lines.is_closed() {
            waiting_count = self
                .waiting
                .has_room
                .wait(waiting_count)
                .unwrap_or_else(PoisonError::into_inner);
        }
        *waiting_count += line.len();
        self.lines.send(line).is_ok()
    }
}

impl OutputLines {
    pub async fn recv(&mut self) -> Option<String> {
        let line = self.lines.recv().await;
        self.make_room(line)
    }

    pub fn blocking_recv(&mut self) -> Option<String> {
        let line = self.lines.blocking_recv();
        self.make_room(line)
    }

    pub fn take_waiting(&mut self) -> Option<String> {
        let line = self.lines.try_recv().ok();
        self.make_room(line)
    }

    pub fn close(&mut self) {
        self.lines.close();
        self.waiting.release(0);
    }

    fn make_room(&self, line: Option<String>) -> Option<String> {
        let line = line?;
        self.waiting.release(line.len());
        Some(line)
    }
}

impl Drop for OutputLines {
    fn drop(&mut self) {
        self.close();
    }
}
