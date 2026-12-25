#[cfg(not(feature = "runner"))]
use orchestration_core::device::Device;
use orchestration_core::identifiers::{DeviceId, RunId};
use orchestration_core::terminal_screen::TerminalSize;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::repository_sources::find_runner_device;
use crate::command_reply::encode_reply;
use crate::live_link_messages::{TerminalPlace, TerminalRequest};
use crate::node::{DeviceSession, Node};
use crate::node_error::NodeError;
use crate::peer_side::connect_terminal;
#[cfg(feature = "runner")]
use crate::runner_bridge::open_own_shell;
#[cfg(not(feature = "runner"))]
use crate::terminals::TerminalChannels;
use crate::terminals::{TerminalId, check_terminal_size};

pub(super) const TERMINAL_COMMAND_NAMES: [&str; 6] = [
    "open_terminal",
    "open_task_terminal",
    "read_terminal",
    "type_terminal",
    "resize_terminal",
    "close_terminal",
];

#[derive(Debug, Deserialize)]
#[serde(tag = "command", deny_unknown_fields)]
pub(super) enum TerminalCommand {
    #[serde(rename = "open_terminal")]
    Open {
        runner_id: DeviceId,
        columns: u16,
        rows: u16,
    },
    #[serde(rename = "open_task_terminal")]
    OpenForTask {
        runner_id: DeviceId,
        run_id: RunId,
        columns: u16,
        rows: u16,
    },
    #[serde(rename = "read_terminal")]
    Read {
        terminal_id: TerminalId,
        seen_version: u64,
    },
    #[serde(rename = "type_terminal")]
    Type {
        terminal_id: TerminalId,
        keys: String,
    },
    #[serde(rename = "resize_terminal")]
    Resize {
        terminal_id: TerminalId,
        columns: u16,
        rows: u16,
    },
    #[serde(rename = "close_terminal")]
    Close { terminal_id: TerminalId },
}

#[derive(Debug, Serialize)]
struct OpenedTerminal {
    terminal_id: TerminalId,
}

pub(super) async fn handle_terminal_command(
    node: &Node,
    command: TerminalCommand,
) -> Result<Value, NodeError> {
    let open_terminals = &node.terminals().open;
    match command {
        TerminalCommand::Open {
            runner_id,
            columns,
            rows,
        } => {
            let size = TerminalSize { columns, rows };
            let session = node.open_session()?;
            let place = TerminalPlace::HomeFolder;
            open_terminal(node, &session, &runner_id, place, size).await
        }
        TerminalCommand::OpenForTask {
            runner_id,
            run_id,
            columns,
            rows,
        } => {
            let size = TerminalSize { columns, rows };
            let session = node.open_session()?;
            let run = session.client().read_run(run_id).await?;
            let place = TerminalPlace::TaskFolder {
                task_id: run.task_id,
                run_number: run.number,
            };
            open_terminal(node, &session, &runner_id, place, size).await
        }
        TerminalCommand::Read {
            terminal_id,
            seen_version,
        } => {
            let reading =
                open_terminals.read_newer_than(terminal_id, seen_version);
            encode_reply(&reading.await?)
        }
        TerminalCommand::Type { terminal_id, keys } => {
            let typing = TerminalRequest::TypeKeys { keys };
            open_terminals.send(terminal_id, typing).await?;
            Ok(Value::Null)
        }
        TerminalCommand::Resize {
            terminal_id,
            columns,
            rows,
        } => {
            let size = TerminalSize { columns, rows };
            let resizing = TerminalRequest::Resize { size };
            open_terminals.send(terminal_id, resizing).await?;
            Ok(Value::Null)
        }
        TerminalCommand::Close { terminal_id } => {
            open_terminals.close(terminal_id);
            Ok(Value::Null)
        }
    }
}

async fn open_terminal(
    node: &Node,
    session: &DeviceSession,
    runner_id: &DeviceId,
    place: TerminalPlace,
    size: TerminalSize,
) -> Result<Value, NodeError> {
    check_terminal_size(size)?;
    let devices = session.client().list_devices().await?;
    let runner = find_runner_device(&devices, runner_id)?;
    let channels = if runner.id == session.account.device.id {
        open_own_shell(node, session, &devices, place, size).await?
    } else {
        connect_terminal(node.peer_side()?, runner, place, size).await?
    };
    let open_terminals = &node.terminals().open;
    let terminal_id = open_terminals.keep(size, channels);
    encode_reply(&OpenedTerminal { terminal_id })
}

#[cfg(not(feature = "runner"))]
fn open_own_shell(
    _node: &Node,
    _session: &DeviceSession,
    _devices: &[Device],
    _place: TerminalPlace,
    _size: TerminalSize,
) -> std::future::Ready<Result<TerminalChannels, NodeError>> {
    std::future::ready(Err(NodeError::RunnerUnavailable))
}
