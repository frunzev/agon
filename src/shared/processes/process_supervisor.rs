use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::thread;

use portable_pty::{
    Child, CommandBuilder, ExitStatus, PtyPair, PtySize, SlavePty,
    native_pty_system,
};
use thiserror::Error;

use super::app_end_watch::{AppEndWatch, watch_for_app_end};
use super::command_specification::CommandSpecification;
use super::output_lines::{OutputLines, OutputSender, open_output_channel};
use super::piped_process::supervise_with_its_children;
use super::program_search::{find_program, find_search_path};

const LINE_FEED: u8 = b'\n';
const MOST_LINE_BYTES: u64 = 16 * 1024 * 1024;
const LEFT_OUT_LINE: &str = "(left out a line of more than 16 MB)";
const CARRIAGE_RETURN: char = '\r';
const MISSING_PROGRAM_REASON: &str = "it is not installed on this computer";
const MISSING_FOLDER_REASON: &str = "the working folder does not exist";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProcessExit {
    Succeeded,
    FailedWithCode(u32),
    KilledBySignal(String),
}

#[derive(Debug, Error)]
pub enum SupervisorError {
    #[error("could not open a terminal: {0}")]
    OpenTerminal(String),
    #[error("could not connect to the input and output of the process")]
    OpenPipes,
    #[error("could not resize the terminal: {0}")]
    ResizeTerminal(String),
    #[error("could not read the terminal output: {0}")]
    ReadOutput(String),
    #[error("could not start {program}: {reason}")]
    StartProcess { program: String, reason: String },
    #[error("could not stop the process: {0}")]
    StopProcess(#[source] std::io::Error),
    #[error("could not wait for the process: {0}")]
    WaitForProcess(#[source] std::io::Error),
    #[error("could not watch over the process: {0}")]
    WatchProcess(#[source] std::io::Error),
    #[error("could not type into the terminal: {0}")]
    WriteInput(#[source] std::io::Error),
}

#[derive(Debug)]
pub struct RunningProcess {
    pub output_lines: OutputLines,
    child: Box<dyn Child + Send + Sync>,
    has_ended: bool,
    app_end_watch: Option<AppEndWatch>,
}

pub fn start_process(
    command: &CommandSpecification,
) -> Result<RunningProcess, SupervisorError> {
    let (terminal, reader) = open_terminal(PtySize::default())?;
    let child = spawn_terminal_command(&*terminal.slave, command)?;
    let child = supervise_with_its_children(child)
        .map_err(|problem| refuse_start(&command.program, &problem))?;

    let (sender, output_lines) = open_output_channel();
    thread::spawn(move || forward_output_lines(reader, &sender));
    RunningProcess::new(output_lines, child)
}

impl RunningProcess {
    pub fn new(
        output_lines: OutputLines,
        child: Box<dyn Child + Send + Sync>,
    ) -> Result<Self, SupervisorError> {
        let mut process = Self {
            output_lines,
            child,
            has_ended: false,
            app_end_watch: None,
        };
        process.app_end_watch = watch_for_app_end(&*process.child)
            .map_err(SupervisorError::WatchProcess)?;
        Ok(process)
    }

    pub fn stop(&mut self) -> Result<(), SupervisorError> {
        if self.has_ended {
            return Ok(());
        }
        self.child.kill().map_err(SupervisorError::StopProcess)?;
        self.has_ended = true;
        Ok(())
    }

    pub fn find_exit(
        &mut self,
    ) -> Result<Option<ProcessExit>, SupervisorError> {
        let found_status = self
            .child
            .try_wait()
            .map_err(SupervisorError::WaitForProcess)?;
        let Some(status) = found_status else {
            return Ok(None);
        };

        self.has_ended = true;
        self.app_end_watch = None;
        Ok(Some(describe_exit_status(&status)))
    }

    pub fn wait_for_exit(&mut self) -> Result<ProcessExit, SupervisorError> {
        let status =
            self.child.wait().map_err(SupervisorError::WaitForProcess)?;
        self.has_ended = true;
        self.app_end_watch = None;
        Ok(describe_exit_status(&status))
    }
}

impl Drop for RunningProcess {
    fn drop(&mut self) {
        if self.stop().is_ok() {
            let _exit = self.wait_for_exit();
        }
    }
}

pub(super) fn open_terminal(
    size: PtySize,
) -> Result<(PtyPair, Box<dyn Read + Send>), SupervisorError> {
    let terminal = native_pty_system().openpty(size).map_err(|problem| {
        SupervisorError::OpenTerminal(problem.to_string())
    })?;
    let reader = terminal
        .master
        .try_clone_reader()
        .map_err(|problem| SupervisorError::ReadOutput(problem.to_string()))?;
    Ok((terminal, reader))
}

pub(super) fn spawn_terminal_command(
    terminal_side: &dyn SlavePty,
    command: &CommandSpecification,
) -> Result<Box<dyn Child + Send + Sync>, SupervisorError> {
    terminal_side
        .spawn_command(build_terminal_command(command)?)
        .map_err(|problem| {
            if is_installed(command) {
                refuse_start(&command.program, &problem)
            } else {
                refuse_start(&command.program, &MISSING_PROGRAM_REASON)
            }
        })
}

fn is_installed(command: &CommandSpecification) -> bool {
    find_program(&command.program, &find_search_path(command)).is_ok()
}

#[must_use]
pub fn refuse_start(program: &str, reason: &impl ToString) -> SupervisorError {
    SupervisorError::StartProcess {
        program: program.to_owned(),
        reason: reason.to_string(),
    }
}

fn build_terminal_command(
    command: &CommandSpecification,
) -> Result<CommandBuilder, SupervisorError> {
    let mut builder = CommandBuilder::new(&command.program);
    builder.args(&command.arguments);
    for (name, value) in &command.environment {
        builder.env(name, value);
    }
    if let Some(directory) = &command.working_directory {
        ensure_working_folder_exists(&command.program, directory)?;
        builder.cwd(directory);
    }
    Ok(builder)
}

fn ensure_working_folder_exists(
    program: &str,
    directory: &Path,
) -> Result<(), SupervisorError> {
    if directory.is_dir() {
        return Ok(());
    }
    let reason = format!("{MISSING_FOLDER_REASON}: {}", directory.display());
    Err(refuse_start(program, &reason))
}

pub(super) fn forward_output_lines(
    reader: Box<dyn Read + Send>,
    sender: &OutputSender,
) {
    let mut buffered_reader = BufReader::new(reader);
    let mut line_bytes = Vec::new();
    while let Ok(read_count) = buffered_reader
        .by_ref()
        .take(MOST_LINE_BYTES)
        .read_until(LINE_FEED, &mut line_bytes)
        && read_count > 0
    {
        let is_cut = line_bytes.last() != Some(&LINE_FEED)
            && u64::try_from(read_count) == Ok(MOST_LINE_BYTES);
        if is_cut {
            line_bytes = LEFT_OUT_LINE.as_bytes().to_vec();
            if buffered_reader.skip_until(LINE_FEED).is_err() {
                return;
            }
        }
        let line = String::from_utf8_lossy(&line_bytes);
        let without_ending = line
            .strip_suffix(char::from(LINE_FEED))
            .unwrap_or(&line)
            .trim_end_matches(CARRIAGE_RETURN);
        if !sender.send(without_ending.to_string()) {
            return;
        }
        line_bytes.clear();
    }
}

pub(super) fn describe_exit_status(status: &ExitStatus) -> ProcessExit {
    if let Some(signal) = status.signal() {
        return ProcessExit::KilledBySignal(signal.to_string());
    }
    if status.success() {
        return ProcessExit::Succeeded;
    }
    ProcessExit::FailedWithCode(status.exit_code())
}
