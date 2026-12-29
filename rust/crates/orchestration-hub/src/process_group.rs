use std::io;
use std::os::unix::process::CommandExt;
use std::process::{Child as StartedProcess, Command, Stdio};
use std::thread;
use std::time::Duration;

use nix::errno::Errno;
use nix::sys::signal::{Signal, killpg};
use nix::unistd::Pid;
use portable_pty::{Child, ChildKiller, ExitStatus};

const HANG_UP_GRACE_PERIOD: Duration = Duration::from_millis(250);
const NOT_A_GROUP_LEADER: &str =
    "the process does not lead its own process group";
const SHELL: &str = "/bin/sh";
const SCRIPT_OPTION: &str = "-c";
const SCRIPT_NAME: &str = "sh";
const STOP_GROUP_ONCE_INPUT_ENDS: &str = "read -r _; \
    kill -s HUP -- \"-$1\"; /bin/sleep \"$2\"; kill -s KILL -- \"-$1\"";

#[derive(Debug)]
pub struct ProcessGroupLeader {
    process: Box<dyn Child + Send + Sync>,
    killer: ProcessGroupKiller,
    has_ended: bool,
}

#[derive(Clone, Debug)]
struct ProcessGroupKiller {
    group: Pid,
}

impl ProcessGroupLeader {
    pub fn new(process: Box<dyn Child + Send + Sync>) -> io::Result<Self> {
        let process_id =
            process.process_id().ok_or(io::ErrorKind::NotFound)?;
        let group = find_group(process_id)?;
        ensure_group_exists(group)?;
        Ok(Self {
            process,
            killer: ProcessGroupKiller { group },
            has_ended: false,
        })
    }

    // A sandbox whose outer process was killed runs on without it.
    fn note_end(&mut self, status: &ExitStatus) -> io::Result<()> {
        let was_killed = status.signal().is_some();
        if was_killed && !self.has_ended {
            send_to_group(self.killer.group, Signal::SIGKILL)?;
        }
        self.has_ended = true;
        Ok(())
    }
}

impl ChildKiller for ProcessGroupLeader {
    fn kill(&mut self) -> io::Result<()> {
        self.killer.kill()
    }

    fn clone_killer(&self) -> Box<dyn ChildKiller + Send + Sync> {
        self.killer.clone_killer()
    }
}

impl Child for ProcessGroupLeader {
    fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        let status = self.process.try_wait()?;
        if let Some(status) = &status {
            self.note_end(status)?;
        }
        Ok(status)
    }

    fn wait(&mut self) -> io::Result<ExitStatus> {
        let status = self.process.wait()?;
        self.note_end(&status)?;
        Ok(status)
    }

    fn process_id(&self) -> Option<u32> {
        self.process.process_id()
    }
}

impl ChildKiller for ProcessGroupKiller {
    fn kill(&mut self) -> io::Result<()> {
        stop_process_group(self.group)
    }

    fn clone_killer(&self) -> Box<dyn ChildKiller + Send + Sync> {
        Box::new(self.clone())
    }
}

pub(crate) fn find_group(process_id: u32) -> io::Result<Pid> {
    let raw_process_id =
        i32::try_from(process_id).map_err(io::Error::other)?;
    Ok(Pid::from_raw(raw_process_id))
}

fn ensure_group_exists(group: Pid) -> io::Result<()> {
    let existence_check: Option<Signal> = None;
    let has_no_group = killpg(group, existence_check) == Err(Errno::ESRCH);
    if has_no_group {
        return Err(io::Error::other(NOT_A_GROUP_LEADER));
    }
    Ok(())
}

pub(crate) fn start_group_watcher(group: u32) -> io::Result<StartedProcess> {
    let grace_seconds = HANG_UP_GRACE_PERIOD.as_secs_f32();
    Command::new(SHELL)
        .args([SCRIPT_OPTION, STOP_GROUP_ONCE_INPUT_ENDS, SCRIPT_NAME])
        .args([group.to_string(), grace_seconds.to_string()])
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
}

pub(crate) fn stop_process_group(group: Pid) -> io::Result<()> {
    send_to_group(group, Signal::SIGHUP)?;
    thread::sleep(HANG_UP_GRACE_PERIOD);
    send_to_group(group, Signal::SIGKILL)
}

fn send_to_group(group: Pid, signal: Signal) -> io::Result<()> {
    let sending = killpg(group, signal);
    if sending.is_err_and(is_group_already_gone) {
        return Ok(());
    }
    sending.map_err(io::Error::from)
}

const fn is_group_already_gone(problem: Errno) -> bool {
    let has_no_process = matches!(problem, Errno::ESRCH);
    let has_only_exited_processes = matches!(problem, Errno::EPERM);
    has_no_process || has_only_exited_processes
}
