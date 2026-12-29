use std::sync::Arc;
use std::thread;

use orchestration_core::terminal_screen::TerminalSize;
use orchestration_hub::interactive_terminal::{
    InteractiveTerminal, TerminalKeyboard, TerminalProcess, TerminalResizer,
    TerminalStopper, start_interactive_terminal,
};
use orchestration_hub::process_supervisor::SupervisorError;
use orchestration_runner::run_guard::RunGuard;
use tokio::sync::{OwnedSemaphorePermit, Semaphore, mpsc, oneshot};

use super::shell_places::{ShellSurroundings, describe_shell, refuse_shell};
use super::terminal_channels::{TerminalChannels, create_terminal_channels};
use super::terminal_limits::WAITING_OUTPUT_LIMIT;
use super::terminal_limits::check_terminal_size;
use crate::live_link_messages::{TerminalPlace, TerminalRequest};
use crate::node_error::NodeError;

const MOST_OPEN_SHELLS: usize = 8;

#[derive(Debug)]
pub(crate) struct ShellDesk {
    free_places: Arc<Semaphore>,
}

#[derive(Debug)]
struct OpenShell {
    stopper: TerminalStopper,
    process: TerminalProcess,
    _guard: Option<RunGuard>,
    _taken_place: OwnedSemaphorePermit,
}

impl Default for ShellDesk {
    fn default() -> Self {
        Self {
            free_places: Arc::new(Semaphore::new(MOST_OPEN_SHELLS)),
        }
    }
}

impl Drop for OpenShell {
    fn drop(&mut self) {
        if self.stopper.stop().is_ok() {
            let _exit = self.process.wait_for_exit();
        }
    }
}

impl ShellDesk {
    pub(crate) async fn open(
        &self,
        place: TerminalPlace,
        size: TerminalSize,
        surroundings: ShellSurroundings,
    ) -> Result<TerminalChannels, NodeError> {
        check_terminal_size(size)?;
        let taken_place = Arc::clone(&self.free_places)
            .try_acquire_owned()
            .map_err(|_| NodeError::TooManyTerminals(MOST_OPEN_SHELLS))?;
        let starting = tokio::task::spawn_blocking(move || {
            start_shell(place, size, surroundings)
        });
        let (terminal, guard) = starting.await??;

        let (mut near_end, far_end) = create_terminal_channels();
        near_end.texts = terminal.output;
        let shell = OpenShell {
            stopper: terminal.stopper,
            process: terminal.process,
            _guard: guard,
            _taken_place: taken_place,
        };
        let (keyboard, resizer) = (terminal.keyboard, terminal.resizer);
        thread::spawn(move || {
            follow_requests(far_end.requests, keyboard, &resizer)
        });
        tokio::spawn(stop_when_closed(shell, far_end.closed));
        Ok(near_end)
    }
}

fn start_shell(
    place: TerminalPlace,
    size: TerminalSize,
    surroundings: ShellSurroundings,
) -> Result<(InteractiveTerminal, Option<RunGuard>), NodeError> {
    let shell = describe_shell(place, &surroundings)?;
    let terminal =
        start_interactive_terminal(&shell, size, WAITING_OUTPUT_LIMIT)
            .map_err(refuse_shell)?;
    Ok((terminal, surroundings.guard))
}

async fn stop_when_closed(shell: OpenShell, closed: oneshot::Receiver<()>) {
    let _closed_by_owner = closed.await;
    tokio::task::spawn_blocking(move || drop(shell));
}

fn follow_requests(
    mut requests: mpsc::Receiver<TerminalRequest>,
    mut keyboard: TerminalKeyboard,
    resizer: &TerminalResizer,
) -> Result<(), SupervisorError> {
    while let Some(request) = requests.blocking_recv() {
        match request {
            TerminalRequest::TypeKeys { keys } => keyboard.send_keys(&keys)?,
            TerminalRequest::Resize { size } => resizer.resize(size)?,
        }
    }
    Ok(())
}
